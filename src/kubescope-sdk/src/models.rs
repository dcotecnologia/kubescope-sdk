//! The data the app and its extensions share: the rows of the lists.
//! Ported from `kubescope.sdk.models`.

/// The most squares a workload shows, one for each replica.
pub const MAX_REPLICA_SQUARES: i64 = 5;

/// The most a Deployment may be scaled to.
pub const MAX_REPLICAS: i64 = 10_000;

/// The kinds of resource that the app reads, and that can be changed, by name.
pub const RESOURCE_KINDS: [&str; 26] = [
    "ConfigMap",
    "CronJob",
    "DaemonSet",
    "Deployment",
    "EndpointSlice",
    "Endpoints",
    "Event",
    "HorizontalPodAutoscaler",
    "Ingress",
    "IngressClass",
    "Job",
    "Lease",
    "LimitRange",
    "MutatingWebhookConfiguration",
    "NetworkPolicy",
    "Pod",
    "PodDisruptionBudget",
    "PriorityClass",
    "ReplicaSet",
    "ReplicationController",
    "ResourceQuota",
    "RuntimeClass",
    "Secret",
    "Service",
    "StatefulSet",
    "ValidatingWebhookConfiguration",
];

/// The list views that show workloads, and the Kubernetes kind each one lists.
pub const WORKLOAD_VIEWS: [(&str, &str); 7] = [
    ("deployments", "Deployment"),
    ("statefulsets", "StatefulSet"),
    ("daemonsets", "DaemonSet"),
    ("replicasets", "ReplicaSet"),
    ("replicationcontrollers", "ReplicationController"),
    ("jobs", "Job"),
    ("cronjobs", "CronJob"),
];
/// The list view of the events of the cluster, and the kind it lists.
pub const EVENT_VIEWS: [(&str, &str); 1] = [("events", "Event")];
/// The list views that show network resources, and the kind each one lists.
pub const NETWORK_VIEWS: [(&str, &str); 6] = [
    ("services", "Service"),
    ("endpointslices", "EndpointSlice"),
    ("endpoints", "Endpoints"),
    ("ingresses", "Ingress"),
    ("ingressclasses", "IngressClass"),
    ("networkpolicies", "NetworkPolicy"),
];
/// The list views that show configuration resources, and the kind each one lists.
pub const CONFIG_VIEWS: [(&str, &str); 13] = [
    ("configmaps", "ConfigMap"),
    ("secrets", "Secret"),
    ("resourcequotas", "ResourceQuota"),
    ("limitranges", "LimitRange"),
    ("horizontalpodautoscalers", "HorizontalPodAutoscaler"),
    ("poddisruptionbudgets", "PodDisruptionBudget"),
    ("priorityclasses", "PriorityClass"),
    ("runtimeclasses", "RuntimeClass"),
    ("leases", "Lease"),
    ("mutatingwebhooks", "MutatingWebhookConfiguration"),
    ("validatingwebhooks", "ValidatingWebhookConfiguration"),
    ("nodegroups", "NodeGroup"),
    ("addons", "Addon"),
];
/// The views that list Amazon EKS objects: not namespaced, so the namespace and
/// the filters do not apply.
pub const EKS_VIEWS: [&str; 1] = ["nodegroups"];

/// Every view that lists plain resources in the shared table.
pub fn resource_views() -> Vec<(&'static str, &'static str)> {
    EVENT_VIEWS
        .iter()
        .chain(NETWORK_VIEWS.iter())
        .chain(CONFIG_VIEWS.iter())
        .copied()
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
pub struct PodInfo {
    pub namespace: String,
    pub name: String,
    pub phase: String,
    pub ready: usize,
    pub total: usize,
    pub age: String,
    pub containers: Vec<String>,
    pub restarts: u64,
    /// Cores in use; `None` without metrics-server.
    pub cpu: Option<f64>,
    pub memory: Option<f64>,
    /// (kind, name) of the controlling workload.
    pub owner: Option<(String, String)>,
    pub init_containers: Vec<String>,
    /// One per container: running, pending, error or terminated.
    pub container_states: Vec<String>,
    /// Where it runs, empty until it is scheduled.
    pub node: String,
    /// Guaranteed, Burstable or BestEffort.
    pub qos: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Workload {
    pub namespace: String,
    pub kind: String,
    pub name: String,
    pub ready: i64,
    pub desired: i64,
    pub age: String,
    /// Jobs and CronJobs name their own state.
    pub state: Option<String>,
    /// CronJobs only.
    pub schedule: Option<String>,
    /// "key=value, ..." the Pods are placed by.
    pub node_selector: String,
    /// Of the Pod template.
    pub containers: Vec<String>,
    pub init_containers: Vec<String>,
}

impl Workload {
    pub fn status(&self) -> &str {
        if let Some(state) = &self.state {
            state
        } else if self.desired == 0 {
            "Scaled to zero"
        } else if self.ready == self.desired {
            "Healthy"
        } else if self.ready > 0 {
            "Degraded"
        } else {
            "Unavailable"
        }
    }

    /// One state for each replica, as the colored squares of the list show
    /// them: running, pending, error or terminated. A Job or CronJob has one,
    /// for its own state.
    pub fn states(&self) -> Vec<&'static str> {
        if let Some(state) = &self.state {
            return vec![match state.as_str() {
                "Running" | "Active" => "running",
                "Pending" => "pending",
                "Failed" => "error",
                _ => "terminated",
            }];
        }
        if self.desired == 0 {
            return vec!["terminated"];
        }
        let shown = self.desired.min(MAX_REPLICA_SQUARES);
        let mut running = self.ready.min(self.desired) * shown / self.desired;
        if self.ready != 0 && running == 0 {
            running = 1; // some replicas are up, however many there are
        }
        let missing = if self.ready != 0 { "pending" } else { "error" };
        let mut states = vec!["running"; running.max(0) as usize];
        states.extend(vec![missing; (shown - running).max(0) as usize]);
        states
    }
}

/// How many resources of one kind there are, and how many are healthy (ok),
/// still coming up or degraded (warning), or failing (bad). The rest are idle
/// on purpose, such as a Deployment scaled to zero.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KindSummary {
    pub total: usize,
    pub ok: usize,
    pub warning: usize,
    pub bad: usize,
}

/// One row of a resource list.
#[derive(Debug, Clone, PartialEq)]
pub struct ClusterResource {
    /// Empty for the kinds that belong to the whole cluster.
    pub namespace: String,
    pub kind: String,
    pub name: String,
    /// What the kind shows between its name and its age.
    pub values: Vec<String>,
    pub age: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClusterEvent {
    pub uid: String,
    pub kind_of_event: String,
    pub reason: String,
    pub namespace: String,
    pub kind: String,
    pub name: String,
    pub message: String,
    pub count: u64,
    /// Seconds since the epoch.
    pub first_seen: f64,
    pub last_seen: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SearchHit {
    pub kind: String,
    /// Empty for the kinds that belong to the whole cluster.
    pub namespace: String,
    pub name: String,
}

/// CPU cores as the lists show them: millicores under one core, cores above.
pub fn format_cpu(cores: Option<f64>) -> String {
    match cores {
        None => "—".to_string(),
        Some(cores) if cores < 1.0 => format!("{:.0}m", cores * 1000.0),
        Some(cores) => format!("{cores:.2}"),
    }
}

/// Memory as the lists show it.
pub fn format_memory(size: Option<f64>) -> String {
    size.map_or_else(|| "—".to_string(), format_bytes)
}

/// A size in bytes, in GiB from one up and in MiB below.
pub fn format_bytes(size: f64) -> String {
    let gibibytes = size / 2f64.powi(30);
    if gibibytes >= 1.0 {
        return format!("{gibibytes:.1} GiB");
    }
    format!("{:.0} MiB", size / 2f64.powi(20))
}

#[cfg(test)]
mod catalog_tests {
    use super::*;

    #[test]
    fn every_view_lists_a_kind_and_the_resource_views_are_the_three_groups() {
        assert_eq!(resource_views().len(), 1 + 6 + 13);
        for (_, kind) in WORKLOAD_VIEWS {
            assert!(RESOURCE_KINDS.contains(&kind));
        }
        assert!(
            EKS_VIEWS
                .iter()
                .all(|view| CONFIG_VIEWS.iter().any(|(v, _)| v == view))
        );
        assert!(RESOURCE_KINDS.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn cpu_and_memory_are_worded_as_the_lists_word_them() {
        assert_eq!(format_cpu(None), "—");
        assert_eq!(format_cpu(Some(0.25)), "250m");
        assert_eq!(format_cpu(Some(0.0005)), "0m");
        assert_eq!(format_cpu(Some(2.0)), "2.00");
        assert_eq!(format_memory(None), "—");
        assert_eq!(format_memory(Some(268_435_456.0)), "256 MiB");
        assert_eq!(format_memory(Some(1_610_612_736.0)), "1.5 GiB");
    }
}

/// A database instance of Amazon RDS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdsInstance {
    /// The account number of the context, or its profile.
    pub account: String,
    pub region: String,
    pub identifier: String,
    pub engine: String,
    pub version: String,
    /// The instance class, such as `db.t3.micro`.
    pub size: String,
    pub status: String,
    /// GiB.
    pub storage: i64,
    pub multi_az: bool,
    pub endpoint: String,
    /// The one the endpoint listens on.
    pub port: i64,
    /// The AWS CLI profile of the context, if it has one.
    pub profile: String,
    /// The VPC of its subnet group.
    pub vpc: String,
}

/// An EC2 instance that Systems Manager can open a session on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SsmTarget {
    pub instance_id: String,
    pub name: String,
    pub vpc: String,
    /// In the VPC of the database it is meant to reach.
    pub same_vpc: bool,
}

/// A log file of an RDS instance, such as `error/postgresql.log.2026-11-12-03`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdsLogFile {
    pub name: String,
    /// Bytes.
    pub size: i64,
    /// When it was last written, in milliseconds since 1970.
    pub written: i64,
}
