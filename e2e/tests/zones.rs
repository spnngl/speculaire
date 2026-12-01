//! Zones end to end (D196, D223): an agent whose `zone` is "auto" reads its own `Node` with the kubelet's certificate,
//! and takes the node's `topology.kubernetes.io/zone` label as its zone. On the IPv4 pass only: the read does not
//! depend on the family.
#![expect(
    clippy::unwrap_used,
    reason = "the helpers of a test fail it by panicking"
)]

use std::time::{Duration, Instant};

use e2e::node::CONFIG;
use e2e::{Cluster, IpFamily};

const LABEL: &str = "topology.kubernetes.io/zone";
const KNOWN: &str = "speculaire_zone_known";
const ABSENT: &str = r#"speculaire_zone_reads_total{result="absent"}"#;
const DENIED: &str = r#"speculaire_zone_reads_total{result="denied"}"#;
/// `config.poll_interval` of the e2e config: the agent applies a reload at once, and its poll at the latest.
const POLL: Duration = Duration::from_secs(10);
/// Where the test keeps the agent's config while it edits it.
const SAVED: &str = "/etc/speculaire/config.toml.zones";

/// A worker whose agent's zone the test changes; dropping it removes the label, puts the config back and has the
/// agent read its node again, so that it ends with no zone.
struct Worker {
    cluster: Cluster,
    name: String,
}

impl Worker {
    fn sh(&self, script: &str) -> String {
        let output = self
            .cluster
            .exec_output(&self.name, &["sh", "-c", script])
            .unwrap();
        assert!(output.success, "{script}: {output:?}");
        output.stdout
    }

    fn series(&self, name: &str) -> f64 {
        self.cluster
            .metrics(&self.name)
            .unwrap()
            .get(name)
            .unwrap_or(0.0)
    }

    /// Waits until `series` is `done`, at most `within`; how long it took.
    fn wait(&self, series: &str, within: Duration, done: impl Fn(f64) -> bool) -> Duration {
        let start = Instant::now();
        loop {
            let value = self.series(series);
            if done(value) {
                return start.elapsed();
            }
            assert!(
                start.elapsed() < within,
                "{series} is {value} after {within:?}"
            );
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// Sets the agent's `zone` to `zone` and has it read its config again, as a reload does.
    fn zone(&self, zone: &str) {
        self.sh(&format!(
            "sed -i 's/^#\\{{0,1\\}}zone = .*$/zone = \"{zone}\"/' {CONFIG} && grep -q '^zone = \"{zone}\"$' {CONFIG}"
        ));
        self.cluster.reload_agent(&self.name).unwrap();
        // Two hangups in a row may reach the agent as one: each reload gets a second of its own.
        std::thread::sleep(Duration::from_secs(1));
    }

    /// Has the agent read its node again: no zone, then "auto".
    fn read_again(&self) {
        self.zone("");
        self.zone("auto");
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self
            .cluster
            .kubectl(&["label", "node", &self.name, &format!("{LABEL}-")]);
        let _ = self.cluster.exec(
            &self.name,
            &[
                "sh",
                "-c",
                &format!("sed -i 's/^zone = .*$/zone = \"\"/' {CONFIG}"),
            ],
        );
        let _ = self.cluster.reload_agent(&self.name);
        std::thread::sleep(Duration::from_secs(1));
        let _ = self
            .cluster
            .exec(&self.name, &["sh", "-c", &format!("mv {SAVED} {CONFIG}")]);
        let _ = self.cluster.reload_agent(&self.name);
    }
}

#[test]
#[ignore = "needs a kind cluster: just e2e <runtime> <version>"]
fn agents_learn_their_zone_from_their_node() {
    let cluster = Cluster::from_env();
    if cluster.ip_family() == IpFamily::Dual {
        return;
    }
    let name = cluster.second_worker();
    let worker = Worker { cluster, name };
    worker.sh(&format!("cp -p {CONFIG} {SAVED}"));
    // The agent read its node when it started, and found no label: kind sets labels when it creates the node only.
    worker.wait(ABSENT, POLL, |reads| reads >= 1.0);
    assert!(worker.series(KNOWN) < 1.0);
    let absent = worker.series(ABSENT);
    worker.read_again();
    worker.wait(ABSENT, POLL, |reads| reads > absent);
    assert!(worker.series(KNOWN) < 1.0);

    worker
        .cluster
        .kubectl(&["label", "node", &worker.name, &format!("{LABEL}=e2e-a")])
        .unwrap();
    worker.zone("");
    let start = Instant::now();
    worker.zone("auto");
    worker.wait(KNOWN, POLL, |known| known >= 1.0);
    eprintln!("zone known {:?} after the reload", start.elapsed());
    assert!(
        worker.series(DENIED) < 1.0,
        "the Node authorizer lets a node read its own Node"
    );
}
