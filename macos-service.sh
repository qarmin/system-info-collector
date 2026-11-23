#!/bin/bash
# The macOS counterpart of system-info-collector.service, run as root on the Mac by `just install_mac`.
#   macos-service.sh install <binary> <port> <collect arguments...>
#   macos-service.sh uninstall
set -euo pipefail

label=io.github.qarmin.system-info-collector
dir=/usr/local/system-info-collector
binary=$dir/system_info_collector
plist=/Library/LaunchDaemons/$label.plist
firewall=/usr/libexec/ApplicationFirewall/socketfilterfw

[[ $EUID -eq 0 ]] || { echo "run as root" >&2; exit 1; }

stop() {
    launchctl bootout "system/$label" 2>/dev/null || true
    "$firewall" --remove "$binary" >/dev/null 2>&1 || true
}

xml_escape() {
    local s=${1//&/&amp;}
    s=${s//</&lt;}
    printf '%s' "${s//>/&gt;}"
}

install() {
    local source=$1 port=$2
    shift 2
    stop
    mkdir -p "$dir"
    /usr/bin/install -m 755 "$source" "$binary"

    local arguments="<string>$binary</string><string>collect</string><string>-d</string><string>$dir/data.csv</string><string>--session-dir</string><string>$dir/sessions</string><string>-s</string><string>-P</string><string>$port</string>"
    local argument
    for argument in "$@"; do
        arguments+="<string>$(xml_escape "$argument")</string>"
    done

    # Runs as root, as only root sees other users' processes; KeepAlive restarts it whenever it exits.
    cat > "$plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>$label</string>
    <key>ProgramArguments</key><array>$arguments</array>
    <key>WorkingDirectory</key><string>$dir</string>
    <key>RunAtLoad</key><true/>
    <key>KeepAlive</key><true/>
    <key>ThrottleInterval</key><integer>5</integer>
    <key>StandardOutPath</key><string>$dir/collector.log</string>
    <key>StandardErrorPath</key><string>$dir/collector.log</string>
</dict>
</plist>
EOF
    chown root:wheel "$plist"
    chmod 644 "$plist"
    plutil -lint "$plist" >/dev/null

    # A local build is only ad-hoc signed, so the application firewall drops incoming connections
    # unless the binary is allowed - again after every build, as the rule is tied to its signature.
    if "$firewall" --getglobalstate | grep -q 'State = [12]'; then
        "$firewall" --add "$binary" >/dev/null
        "$firewall" --unblockapp "$binary" >/dev/null
    fi

    launchctl enable "system/$label"
    launchctl bootstrap system "$plist"

    local attempt
    for attempt in $(seq 20); do
        if curl -fs -o /dev/null "http://127.0.0.1:$port/"; then
            echo "system-info-collector is running: http://$(ipconfig getifaddr en0 2>/dev/null || hostname):$port"
            return
        fi
        sleep 0.5
    done
    echo "the dashboard on port $port did not answer, see $dir/collector.log:" >&2
    tail -20 "$dir/collector.log" >&2 || true
    exit 1
}

case ${1:-} in
    install)
        shift
        install "$@"
        ;;
    uninstall)
        stop
        rm -f "$plist"
        echo "removed the service; data stays in $dir"
        ;;
    *)
        echo "usage: $0 install <binary> <port> <collect arguments...> | uninstall" >&2
        exit 2
        ;;
esac
