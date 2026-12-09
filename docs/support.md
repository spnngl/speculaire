# Support

## Known limits

Each line is a limit a decision accepts; the decision says why. A change that adds or lifts one edits this list.

### Gate

- **containerd 2.3:** the image identity is the name annotation, checked by chain ID: a retag between pull and create to an image with identical layers and another config passes. containerd 2.4 closes it (D170, D242).
- **Agent down, containerd before 2.3.8 or 2.4.3, CRI-O before 1.38:** the first container created in a pod that already runs starts ungated, and under `enforce` a creation a stalled agent does not answer starts ungated (D180, D198, D243, D254).
- **Under `enforce`:** an agent that stalls or crashes mid-call rejects that creation, and the kubelet retries it. A change of `gate.mode` registers with NRI again: creations in that moment pass ungated, as at any agent restart (D198).
- **The agent's own pods** start ungated on their node: whoever publishes a chart version picks the image every node runs (D213).
- **The tolerate annotation:** under the unit, or with the chart's `admissionPolicy.enabled: false`, any pod may set it, and starts ungated while the agent is down. The chart's policy allows it only in the release namespace and `admissionPolicy.namespaces`; installing the chart needs the right to create cluster-scoped admission policies (D260).
- **A tightened policy** applies once images are verified again, normally within seconds (D21).
- **CRI-O:** every name of an image chooses its policies, so CRI-O can reject what containerd allows (D65, D179).
- **CRI-O:** an image whose platform manifest is in neither the artifact store nor the blob cache, as one pulled before the agent ran and since evicted, is `Unverifiable` (D172).
- **A CRI client other than the kubelet** that sets no `user_specified_image` gets the image's first reference: that name chooses the policies (D179).
- **At agent start,** fetches and new images wait up to 5 s for the running containers' images to be asked. A container started and stopped between two NRI connections of the agent is never seen; the warning goes to the journal only (D175).
- **A rebooted worker** under `required_plugins` starts its other pods about 10 s after the agent, at the kubelet's first back-off (D209).
- **A node that pulls without a 1 s pause** for a long time discovers the images already on it only afterwards; the gate still asks for each image it waits on (D240).

### Registries and peers

- **An image reachable only through a pod's pull secret** is `Unverifiable`: the agent reads the node's registry config, never pull secrets (D17).
- **A registry whose token server needs the endpoint's headers** fails to authenticate through the mirror, and the runtime pulls it from upstream, without peers (D218).
- **containerd's `--root` flag** is invisible to the agent: such a node serves peers from containerd's content service only (D110).
- **containerd:** a peer's wrong blob fails that pull; the kubelet's retry goes upstream or to other peers (D244).
- **CRI-O:** the agent relays every pull from a mirrored registry; while it is down, CRI-O pulls from upstream (D66).
- **CRI-O:** the blob cache takes up to `blob_cache.max_size` of disk beside CRI-O's storage, and 10 to 18 ms of CPU per MB relayed (D67).
- **CRI-O:** it watches `registries.conf.d` only if the directory existed when it started, else reads `configure`'s drop-in at its next restart. A pull within 200 ms of `unconfigure` fails over to its next source (D201).
- **Registries learn the agent's version** from its `User-Agent` (D111).
- **Prewarm:** a node downloads layers it already runs, and on containerd keeps each twice, as a blob and as a snapshot (D195). Upstream pulls of each image grow with the zones, `prewarm.seeds` per zone (D220).

### Node and cluster

- **kubeadm layouts only;** P2P stays off until the kubelet client certificate exists (D16).
- **A kubelet certificate rotation** reaches new handshakes up to one `config.poll_interval` late. A node of another kubeadm cluster fails with `BadSignature`, since kubeadm names every cluster CA `kubernetes` (D95).
- **Registry config:** a change more than four directories below a watched root is read on SIGHUP only (D91). Two writes to one file within a tick of the kernel's coarse clock look like one: the second is read at the next change or on SIGHUP (D93, D96). A credential file that does not parse hides the logins of the files after it (D92).
- **`zone = "auto"`:** an agent whose `Node` has no zone label asks the API server for it once a minute (D223).
- **Reflector memory:** at 10,000 agents a reflector needs a memory limit above 384 MiB (D206).
- **More than 4 CPUs:** the agent runs 4 worker threads, so concurrent pulls and a reflector's streams share 4 cores (D245).
- **Native histograms** appear only in the protobuf exposition: a scraper that asks for text, or a backend without native histograms, sees counters and gauges only (D34).
- **The heap has no allocator hardening:** plain mimalloc, without secure mode (D217).
- **A renamed metric** is exported under both names, doubling its series, until the old name goes two minors later (D251).
- **The chart** runs the image its version pins: a release reaches chart users once spnngl/images and spnngl/charts have each merged its bump (D213, D228).
