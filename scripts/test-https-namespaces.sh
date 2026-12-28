#!/usr/bin/env bash
# Opt-in private-link fixture. Setup alone uses root; test programs do not.
set -euo pipefail
if [[ $EUID != 0 || -z ${SUDO_USER:-} || $SUDO_USER == root ]]; then
    echo 'Run with sudo from an unprivileged account on a disposable Linux runner.' >&2
    exit 2
fi
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
client="svrg14c$$"
peer="svrg14p$$"
a="gc$$"
b="gp$$"
client_created=0
peer_created=0
link_created=0
cleanup() {
    status=$?
    trap - EXIT
    # A timed-out nested sudo command must not leave peers holding namespaces alive.
    for namespace in "$client" "$peer"; do
        if [[ $namespace == "$client" && $client_created == 0 ]] || [[ $namespace == "$peer" && $peer_created == 0 ]]; then continue; fi
        mapfile -t children < <(ip netns pids "$namespace")
        if (( ${#children[@]} )); then kill -KILL "${children[@]}" 2>/dev/null || true; fi
    done
    if (( link_created )); then ip link del "$a" 2>/dev/null || true; fi
    if (( client_created )); then ip netns del "$client" || status=1; fi
    if (( peer_created )); then ip netns del "$peer" || status=1; fi
    exit "$status"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
ip netns add "$client"
client_created=1
ip netns add "$peer"
peer_created=1
ip link add "$a" type veth peer name "$b"
link_created=1
ip link set "$a" netns "$client"
# Once moved, deleting the client namespace also removes the link pair.
link_created=0
ip link set "$b" netns "$peer"
ip -n "$client" address add 192.0.2.1/29 dev "$a"
ip -n "$peer" address add 192.0.2.2/29 dev "$b"
ip -n "$peer" address add 192.0.2.3/29 dev "$b"
ip -n "$client" link set lo up
ip -n "$peer" link set lo up
ip -n "$client" link set "$a" up
ip -n "$peer" link set "$b" up
ip netns exec "$peer" runuser -u "$SUDO_USER" -- \
    python3 "$root/scripts/test-https-local-interface.py" \
    --address 192.0.2.2 --client-netns "$client" --native --isolation --neighbor-address 192.0.2.3
