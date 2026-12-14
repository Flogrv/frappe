import QtQuick
import Quickshell.Io
import qs.Commons as Commons
import qs.Ui

// Opens Frappe. Hovering shows your speed and streak, which the app works out.
BarWidget {
  id: root
  moduleName: "io.github.flogrv.frappe"

  readonly property string page: "https://github.com/Flogrv/frappe#install"
  property bool installed: true
  property string summary: ""

  function refresh() {
    if (!reader.running) reader.running = true
  }

  function open() {
    if (!root.bar) return
    if (root.installed) root.bar.run("omarchy-launch-or-focus '^frappe$' 'uwsm-app -- frappe'")
    else root.bar.run("omarchy-launch-browser " + Commons.Util.shellQuote(root.page))
  }

  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  Process {
    id: reader
    // 127 is the shell's own answer for a command that doesn't exist.
    command: ["sh", "-c", "command -v frappe >/dev/null || exit 127; timeout 5 frappe --summary"]
    stdout: StdioCollector {
      onStreamFinished: root.summary = text.trim()
    }
    onExited: function(exitCode) {
      root.installed = exitCode !== 127
    }
  }

  Timer {
    interval: 60000
    running: true
    repeat: true
    triggeredOnStart: true
    onTriggered: root.refresh()
  }

  BarIconButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: "󰌌"
    tooltipText: {
      if (!root.installed) return "Frappe isn't installed yet. Click to see how."
      return root.summary === "" ? "Frappe" : "Frappe: " + root.summary
    }
    onPressed: root.open()
  }
}
