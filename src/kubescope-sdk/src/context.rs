//! What an extension sees of the app: the contract, never the app itself.
//!
//! The app hands the extension one [`Context`] when it starts. The traits here
//! only describe it, together with the permissions and the errors that belong to
//! the contract; the code behind them lives in the app. Nothing in this crate
//! depends on the app, so it can be published on its own.
//!
//! The permissions catch mistakes and tell the person what an extension does;
//! they are not a sandbox, because an extension is Rust that runs in the app, so
//! only install one from a source you trust.
//!
//! Every call may take a while, so an extension makes it off the UI thread.

use std::collections::HashMap;
use std::path::PathBuf;

use serde_json::Value;

use crate::contributions::{Action, Factory, PageSpec, Run};
use crate::errors::{Access, AccessError, ClusterError, CommandError};
use crate::events::Events;
use crate::models::{ClusterEvent, ClusterResource, PodInfo, SearchHit, Workload};

/// The usage of the workloads, by (namespace, kind, name). the replicas, and the
/// CPU and memory in use when there are metrics.
pub type Usage = HashMap<(String, String, String), (i64, Option<f64>, Option<f64>)>;

/// How much of a log to read; zero or `None` is no limit.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogOptions {
    pub tail_lines: u32,
    pub since_time: Option<String>,
    pub since_seconds: u64,
    pub limit_bytes: usize,
}

/// A kind of custom resource: its `group` (which has a dot in it), `version` and
/// `plural` name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomKind {
    pub group: String,
    pub version: String,
    pub plural: String,
}

/// What an extension may read of a cluster, with the credentials and the
/// kubeconfig of the context it names.
pub trait ClusterAccess {
    /// The most that is read of the window of a log.
    fn log_window_bytes(&self) -> usize;
    /// The namespaces and the replicated workloads (Deployments, ...).
    fn get_workloads(
        &self,
        context: &str,
        namespace: Option<&str>,
        kinds: &[&str],
    ) -> Access<(Vec<String>, Vec<Workload>)>;
    /// The namespaces and the Pods.
    fn get_pods(
        &self,
        context: &str,
        namespace: Option<&str>,
    ) -> Access<(Vec<String>, Vec<PodInfo>)>;
    /// The log of a container of a Pod.
    fn get_pod_logs(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
        container: &str,
        options: &LogOptions,
    ) -> Access<String>;
    /// The CPU and the memory in use of each container of a Pod, or `None` where
    /// there are no metrics.
    fn get_pod_container_usage(
        &self,
        context: &str,
        namespace: &str,
        pod_name: &str,
    ) -> Access<Option<HashMap<String, (f64, f64)>>>;
    /// The usage of the workloads, by (namespace, kind, name).
    fn get_usage(&self, context: &str, namespace: Option<&str>) -> Access<Usage>;
    /// The namespaces and the resources of a kind, as the lists show them.
    fn get_resources(
        &self,
        context: &str,
        namespace: Option<&str>,
        kind: &str,
    ) -> Access<(Vec<String>, Vec<ClusterResource>)>;
    /// The document of one resource.
    fn get_resource_details(
        &self,
        context: &str,
        kind: &str,
        namespace: &str,
        name: &str,
    ) -> Access<Value>;
    /// The name of the main resources of every namespace, sorted by name. A kind
    /// the person may not list is left out instead of failing it all.
    fn search_resources(&self, context: &str) -> Access<Vec<SearchHit>>;
    /// The names of the contexts of the kubeconfig, signed in or not.
    fn list_contexts(&self) -> Access<Vec<String>>;
    /// The most recent events of every namespace whose type is one of `types`
    /// (Normal or Warning), the newest first.
    fn get_events(&self, context: &str, types: &[&str]) -> Access<Vec<ClusterEvent>>;
    /// The list document of a custom resource (a CRD) of `group`, which has a dot
    /// in it, as the cluster gives it. A kind the cluster does not serve fails
    /// with the words of the cluster.
    fn get_custom_resources(
        &self,
        context: &str,
        group: &str,
        version: &str,
        plural: &str,
        namespace: Option<&str>,
    ) -> Access<Value>;
    /// What a program that you start for `context` needs in its environment (the
    /// keys of its integration account), or nothing; add it to your own.
    fn environment(&self, context: &str) -> Access<HashMap<String, String>>;
    /// The chart a Helm release installed; `release` itself when it is not known.
    fn helm_chart_name(&self, context: &str, namespace: &str, release: &str) -> Access<String>;
    /// The https address of the repository a Helm release's chart came from, when
    /// the release says it with the label `kubescope.dev/chart-repo`; else empty.
    fn helm_chart_repository(
        &self,
        context: &str,
        namespace: &str,
        release: &str,
    ) -> Access<String>;
    /// The AWS CLI arguments that name the EKS cluster of a context
    /// (`--cluster-name`, `--region` and `--profile`); fails when it is not one.
    fn eks_target(&self, context: &str) -> Access<Vec<String>>;
    /// The name and the resource group of the AKS cluster of a context; fails
    /// when it is not one.
    fn aks_cluster(&self, context: &str) -> Access<(String, String)>;
    /// The programs and the kubeconfig the app reads the cluster with, in words.
    fn describe_kube(&self) -> Access<String>;
}

/// Where an EKS context signs in to AWS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwsScope {
    pub region: String,
    pub profile: String,
    /// The account id, or the profile when the context has no ARN.
    pub account: String,
}

/// What the AWS account of a cluster context lets an extension read.
pub trait AwsAccess {
    /// Whether this computer works with AWS: an account plugged in, a profile
    /// that signs in with SSO, or `context` is an EKS cluster.
    fn uses_aws(&self, context: Option<&str>) -> Access<bool>;
    /// The region, profile and account of an EKS context; fails when it is not one.
    fn scope(&self, context: &str) -> Access<AwsScope>;
    /// The AWS regions.
    fn regions(&self) -> Vec<String>;
    /// The JSON answer of an AWS CLI command (`["rds", "describe-db-instances"]`),
    /// with the profile or keys of the context, in `region` or else the one of the
    /// context. Only commands that read are run: a service and a verb the app
    /// lists, and no option that changes who or where it asks.
    fn run(&self, context: &str, command: &[String], region: &str) -> Access<Value>;
}

/// The preferences of one extension, apart from the app's and the others'.
pub trait Settings {
    /// What was saved under `key`, or `None`.
    fn get(&self, key: &str) -> Option<Value>;
    /// Save `value` (anything JSON can hold) under `key`.
    fn set(&self, key: &str, value: Value);
}

/// The changes to a cluster. Every one fails with `WriteModeOff` unless the
/// person turned on the write mode, so an extension asks the person before it
/// calls one.
pub trait Writes {
    /// Set the replicas of a Deployment.
    fn scale_deployment(
        &self,
        context: &str,
        namespace: &str,
        name: &str,
        replicas: i64,
    ) -> Access<()>;
    /// Restart the Pods of a Deployment.
    fn restart_deployment(&self, context: &str, namespace: &str, name: &str) -> Access<()>;
    /// Evict a Pod.
    fn evict_pod(&self, context: &str, namespace: &str, name: &str) -> Access<()>;
    /// Delete a Pod.
    fn delete_pod(&self, context: &str, namespace: &str, name: &str) -> Access<()>;
    /// Delete a resource.
    fn delete_resource(&self, context: &str, kind: &str, namespace: &str, name: &str)
    -> Access<()>;
    /// Replace a resource with a document.
    fn replace_resource(
        &self,
        context: &str,
        kind: &str,
        namespace: &str,
        name: &str,
        document: &Value,
    ) -> Access<()>;
    /// Merge `patch` (a JSON merge patch) into a custom resource of `group`,
    /// which has a dot in it.
    fn patch_custom_resource(
        &self,
        context: &str,
        kind: &CustomKind,
        namespace: &str,
        name: &str,
        patch: &Value,
    ) -> Access<()>;
    /// Run the command that updates what the add-ons list shows as installed
    /// (`aws eks update-addon`, `helm upgrade`, `az k8s-extension update`) with
    /// the keys of the context and the kubeconfigs of the app, and return what the
    /// program printed. Nothing else runs.
    fn run_update(&self, context: &str, arguments: &[String]) -> Access<String>;
    /// The same for the command that removes it (`aws eks delete-addon`, `helm
    /// uninstall`, `az k8s-extension delete`).
    fn run_remove(&self, context: &str, arguments: &[String]) -> Access<String>;
}

/// The port forwards of the app, listed on its Forwards page.
pub trait Forwards {
    /// Whether something on this computer already listens on `port`.
    fn port_in_use(&self, port: u16) -> bool;
    /// Run `aws ssm start-session` (`command`, with the document
    /// AWS-StartPortForwardingSessionToRemoteHost) with the keys of `context`, and
    /// show it on the Forwards page; `target` is what it reaches, as host:port.
    /// Only in the write mode; anything but that command is refused. `false` when
    /// `local` is already in use.
    fn start_ssm(
        &self,
        context: &str,
        title: &str,
        command: &[String],
        local: u16,
        target: &str,
    ) -> Access<bool>;
}

/// What the app tells about itself.
pub trait App {
    /// Whether the write mode is on.
    fn write_mode(&self) -> bool;
    /// The language the person chose ("" for the system's).
    fn language(&self) -> String;
    /// The language in use.
    fn resolved_language(&self) -> String;
    /// The names of the languages, for a choice.
    fn language_names(&self) -> Vec<String>;
    /// The name of the language in use.
    fn language_name(&self) -> String;
}

/// What a command of the command line may ask the person.
pub trait Cli {
    /// The context to use: `name` when given and known, else the person chooses.
    fn choose_context(&self, name: Option<&str>) -> Access<String>;
    /// Ask a question that is answered with yes or no.
    fn confirm(&self, question: &str) -> bool;
}

/// What the Settings page asks of the section of an extension.
pub trait SettingsPanel {
    /// Show what is saved.
    fn load(&self);
    /// Save what is shown; `false` when it could not be saved.
    fn save(&self) -> bool;
}

/// A named command of an extension, called with its arguments by name.
pub type Command = std::sync::Arc<dyn Fn(&Value) -> Result<Value, String> + Send + Sync>;

/// The one thing the app hands the extension when it starts.
pub trait Context: Send + Sync {
    /// The id of the extension.
    fn id(&self) -> &str;
    /// What the extension asked for.
    fn permissions(&self) -> &[String];
    fn events(&self) -> &dyn Events;
    fn settings(&self) -> &dyn Settings;
    fn cluster(&self) -> Access<&dyn ClusterAccess>;
    fn aws(&self) -> Access<&dyn AwsAccess>;
    fn forwards(&self) -> Access<&dyn Forwards>;
    fn writes(&self) -> Access<&dyn Writes>;
    /// The context in use, if any.
    fn current_context(&self) -> Option<String>;
    /// What the person sees now, as text.
    fn snapshot(&self) -> String;
    /// Call a named command of the window.
    fn invoke(&self, command: &str, arguments: &Value) -> Result<Value, CommandError>;
    /// The command line, when a command runs; `None` in the window.
    fn cli(&self) -> Option<&dyn Cli>;
    /// A folder of its own for the extension to keep files in.
    fn data_directory(&self) -> PathBuf;
    fn app(&self) -> &dyn App;
    /// Offer a command to the app, named `<id of the extension>.<name>`.
    fn register_command(&self, name: &str, command: Command);
    /// Add a keyboard shortcut the person can change in the Settings; needs
    /// `ui.window`. With `application` it works from every window of the app.
    fn add_shortcut(
        &self,
        action: &str,
        label: &str,
        default: &str,
        handler: Action,
        application: bool,
    ) -> Access<()>;
    /// Call `callback` when the extension is unloaded or reloaded, to close what
    /// it created (a panel, a thread).
    fn on_unload(&self, callback: Action);
    /// Add a panel in the corner of the window; needs `ui.dock`.
    fn add_dock(&self, key: &str, factory: Factory, shortcut: &str) -> Access<()>;
    /// Add a chat panel in the corner of the window, as plain data the app draws; needs
    /// `ui.dock`. An app that does not draw one answers with an error.
    fn add_chat_panel(&self, _panel: crate::ui::ChatPanel) -> Access<()> {
        Err(AccessError::Cluster(ClusterError(
            "This app does not draw chat panels".to_string(),
        )))
    }
    /// Add the bell of the top bar with its panel of notifications; needs `ui.window`. An
    /// app that does not draw one answers with an error.
    fn add_notifications(&self, _panel: crate::ui::NotificationsPanel) -> Access<()> {
        Err(AccessError::Cluster(ClusterError(
            "This app does not draw a bell".to_string(),
        )))
    }
    /// Add a page to the side menu; needs `ui.page`.
    fn add_page(&self, page: PageSpec) -> Access<()>;
    /// Give the side menu the pages `pages`, for entries that are known only while
    /// the app runs. It replaces the pages an earlier `set_pages` with the same
    /// `key` gave. Needs `ui.page`.
    fn set_pages(&self, key: &str, pages: Vec<PageSpec>) -> Access<()>;
    /// Add a kind of tab; needs `ui.tab`.
    fn add_tab_kind(&self, key: &str, factory: Factory) -> Access<()>;
    /// Add a section to the Settings; needs `ui.settings`.
    fn add_settings_section(&self, title: &str, factory: Factory) -> Access<()>;
    /// Offer a color theme, chosen in Settings, Theme, like the ones of the app;
    /// `document` is what a theme file holds. Needs `ui.theme`.
    fn add_theme(&self, theme_id: &str, document: &Value) -> Access<()>;
    /// Add a subcommand of the app; needs `cli`.
    fn add_cli_command(&self, name: &str, run: Run) -> Access<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An extension keeps the context in what it registers, which the app runs from
    /// any thread.
    #[test]
    fn the_context_can_be_shared_between_threads() {
        fn shared<T: Send + Sync + ?Sized>() {}
        shared::<dyn Context>();
        let context: std::sync::Arc<dyn Context> =
            std::sync::Arc::new(crate::testing::ProbeContext::new("a", &[]));
        let moved = context.clone();
        std::thread::spawn(move || assert_eq!(moved.id(), "a"))
            .join()
            .unwrap();
    }

    /// An extension gets these behind `&dyn`, so each must stay object safe.
    #[test]
    fn the_traits_can_be_used_as_objects() {
        fn context(
            _: Option<&dyn Context>,
            _: Option<&dyn ClusterAccess>,
            _: Option<&dyn AwsAccess>,
        ) {
        }
        fn parts(_: Option<&dyn Settings>, _: Option<&dyn Writes>, _: Option<&dyn Forwards>) {}
        fn app(_: Option<&dyn App>, _: Option<&dyn Cli>, _: Option<&dyn SettingsPanel>) {}
        context(None, None, None);
        parts(None, None, None);
        app(None, None, None);
        assert_eq!(LogOptions::default().tail_lines, 0);
    }
}
