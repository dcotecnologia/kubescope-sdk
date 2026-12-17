//! A context for the tests of an extension, and for the app's own tests of its
//! loader: it holds what the extension registers so a test can look at it, keeps
//! its settings in memory, and says "not allowed" to what needs the app itself
//! (the cluster, the AWS account, the forwards and the writes).

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde_json::Value;

use crate::context::{
    App, AwsAccess, Cli, ClusterAccess, Command, Context, Forwards, Settings, Writes,
};
use crate::contributions::{Action, Factory, PageSpec, Run};
use crate::errors::{Access, AccessError, CommandError, PermissionDenied};
use crate::events::{Events, Handler};

#[derive(Default)]
struct Recorded {
    commands: BTreeMap<String, Command>,
    cli: BTreeMap<String, Run>,
    shortcuts: Vec<String>,
    docks: Vec<String>,
    pages: Vec<String>,
    settings_sections: Vec<String>,
    themes: Vec<String>,
    unload: Vec<Action>,
    saved: BTreeMap<String, Value>,
}

/// The context of an extension under test.
pub struct ProbeContext {
    id: String,
    permissions: Vec<String>,
    recorded: Mutex<Recorded>,
}

impl ProbeContext {
    pub fn new(id: &str, permissions: &[&str]) -> Self {
        Self {
            id: id.into(),
            permissions: permissions.iter().map(|p| (*p).to_string()).collect(),
            recorded: Mutex::new(Recorded::default()),
        }
    }

    fn recorded(&self) -> std::sync::MutexGuard<'_, Recorded> {
        self.recorded
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn needs(&self, permission: &str) -> Access<()> {
        if self.permissions.iter().any(|p| p == permission) {
            Ok(())
        } else {
            Err(AccessError::PermissionDenied(PermissionDenied(format!(
                "{} did not ask for {permission}",
                self.id
            ))))
        }
    }

    /// The names of the commands of the command line the extension added.
    pub fn cli_commands(&self) -> Vec<String> {
        self.recorded().cli.keys().cloned().collect()
    }

    /// Run a command of the command line the extension added.
    pub fn run_cli(&self, name: &str, arguments: &[String]) -> Option<i32> {
        let run = self.recorded().cli.get(name).cloned()?;
        Some(run(arguments))
    }

    /// The commands the extension offered, by full name.
    pub fn commands(&self) -> Vec<String> {
        self.recorded().commands.keys().cloned().collect()
    }

    pub fn shortcuts(&self) -> Vec<String> {
        self.recorded().shortcuts.clone()
    }

    pub fn docks(&self) -> Vec<String> {
        self.recorded().docks.clone()
    }

    pub fn pages(&self) -> Vec<String> {
        self.recorded().pages.clone()
    }

    pub fn settings_sections(&self) -> Vec<String> {
        self.recorded().settings_sections.clone()
    }

    pub fn themes(&self) -> Vec<String> {
        self.recorded().themes.clone()
    }

    /// What the extension saved in its settings.
    pub fn saved(&self, key: &str) -> Option<Value> {
        self.recorded().saved.get(key).cloned()
    }

    /// Run what the extension asked to be called when it is unloaded.
    pub fn unload(&self) {
        let callbacks = std::mem::take(&mut self.recorded().unload);
        for callback in callbacks.into_iter().rev() {
            callback();
        }
    }
}

impl Events for ProbeContext {
    fn on(&self, _event: &str, _handler: Handler) -> Box<dyn FnOnce() + Send> {
        Box::new(|| {})
    }
}

impl Settings for ProbeContext {
    fn get(&self, key: &str) -> Option<Value> {
        self.saved(key)
    }

    fn set(&self, key: &str, value: Value) {
        self.recorded().saved.insert(key.into(), value);
    }
}

struct Plain;

impl App for Plain {
    fn write_mode(&self) -> bool {
        false
    }

    fn language(&self) -> String {
        String::new()
    }

    fn resolved_language(&self) -> String {
        "en".into()
    }

    fn language_names(&self) -> Vec<String> {
        vec!["English".into()]
    }

    fn language_name(&self) -> String {
        "English".into()
    }
}

impl Context for ProbeContext {
    fn id(&self) -> &str {
        &self.id
    }

    fn permissions(&self) -> &[String] {
        &self.permissions
    }

    fn events(&self) -> &dyn Events {
        self
    }

    fn settings(&self) -> &dyn Settings {
        self
    }

    fn cluster(&self) -> Access<&dyn ClusterAccess> {
        self.needs("cluster.read")?;
        Err(AccessError::PermissionDenied(PermissionDenied(
            "the probe has no cluster".into(),
        )))
    }

    fn aws(&self) -> Access<&dyn AwsAccess> {
        self.needs("aws.read")?;
        Err(AccessError::PermissionDenied(PermissionDenied(
            "the probe has no AWS account".into(),
        )))
    }

    fn forwards(&self) -> Access<&dyn Forwards> {
        self.needs("forward")?;
        Err(AccessError::PermissionDenied(PermissionDenied(
            "the probe has no forwards".into(),
        )))
    }

    fn writes(&self) -> Access<&dyn Writes> {
        self.needs("cluster.write")?;
        Err(AccessError::PermissionDenied(PermissionDenied(
            "the probe has no cluster".into(),
        )))
    }

    fn current_context(&self) -> Option<String> {
        None
    }

    fn snapshot(&self) -> String {
        String::new()
    }

    fn invoke(&self, command: &str, _arguments: &Value) -> Result<Value, CommandError> {
        Err(CommandError(format!("there is no command {command}")))
    }

    fn cli(&self) -> Option<&dyn Cli> {
        None
    }

    fn data_directory(&self) -> PathBuf {
        std::env::temp_dir().join("kubescope-probe").join(&self.id)
    }

    fn app(&self) -> &dyn App {
        &Plain
    }

    fn register_command(&self, name: &str, command: Command) {
        self.recorded()
            .commands
            .insert(format!("{}.{name}", self.id), command);
    }

    fn add_shortcut(
        &self,
        action: &str,
        _label: &str,
        _default: &str,
        _handler: Action,
        _application: bool,
    ) -> Access<()> {
        self.needs("ui.window")?;
        self.recorded().shortcuts.push(action.into());
        Ok(())
    }

    fn on_unload(&self, callback: Action) {
        self.recorded().unload.push(callback);
    }

    fn add_dock(&self, key: &str, _factory: Factory, _shortcut: &str) -> Access<()> {
        self.needs("ui.dock")?;
        self.recorded().docks.push(key.into());
        Ok(())
    }

    fn add_page(&self, page: PageSpec) -> Access<()> {
        self.needs("ui.page")?;
        self.recorded().pages.push(page.title);
        Ok(())
    }

    fn set_pages(&self, _key: &str, pages: Vec<PageSpec>) -> Access<()> {
        self.needs("ui.page")?;
        self.recorded().pages = pages.into_iter().map(|p| p.title).collect();
        Ok(())
    }

    fn add_tab_kind(&self, _key: &str, _factory: Factory) -> Access<()> {
        self.needs("ui.tab")
    }

    fn add_settings_section(&self, title: &str, _factory: Factory) -> Access<()> {
        self.needs("ui.settings")?;
        self.recorded().settings_sections.push(title.into());
        Ok(())
    }

    fn add_theme(&self, theme_id: &str, _document: &Value) -> Access<()> {
        self.needs("ui.theme")?;
        self.recorded().themes.push(theme_id.into());
        Ok(())
    }

    fn add_cli_command(&self, name: &str, run: Run) -> Access<()> {
        self.needs("cli")?;
        self.recorded().cli.insert(name.into(), run);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn what_needs_a_permission_is_refused_without_it() {
        let probe = ProbeContext::new("acme.tools", &["cli"]);
        assert!(
            probe
                .add_cli_command("go", Arc::new(|args| i32::try_from(args.len()).unwrap()))
                .is_ok()
        );
        let denied = probe
            .add_dock("d", Arc::new(|_| Box::new(())), "")
            .unwrap_err();
        assert_eq!(denied.to_string(), "acme.tools did not ask for ui.dock");
        assert_eq!(probe.run_cli("go", &["a".into()]), Some(1));
        assert_eq!(probe.run_cli("missing", &[]), None);
    }

    #[test]
    fn settings_commands_and_unload_are_kept() {
        let probe = ProbeContext::new("acme.tools", &[]);
        probe.settings().set("k", Value::from(3));
        assert_eq!(probe.settings().get("k"), Some(Value::from(3)));
        probe.register_command("say", Arc::new(|_| Ok(Value::Null)));
        assert_eq!(probe.commands(), ["acme.tools.say"]);
        let counter = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let seen = Arc::clone(&counter);
        probe.on_unload(Arc::new(move || {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }));
        probe.unload();
        probe.unload();
        assert_eq!(counter.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
