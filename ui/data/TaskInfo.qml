import QtQuick
import QtQuick.Layouts
import "../controls"
import "../glass"

ColumnLayout {
    id: info
    property var task: s.task_info.task || {}
    spacing: 10
    Txt {
        text: info.task.name || desk.trv("Chọn tác vụ", "Select a task")
        Layout.fillWidth: true
        strong: true
        size: 16
        wrapMode: Text.Wrap
    }
    Txt {
        text: info.task.description || ""
        visible: !!text
        secondary: true
        Layout.fillWidth: true
        wrapMode: Text.Wrap
    }
    Txt {
        visible: info.task.state === "Paused"
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        text: desk.trv("Đã lưu tiến độ. Tiếp tục từ tài liệu kế tiếp.", "Progress saved. Resume from the next document.")
        color: th.warn
        size: 12
    }
    Repeater {
        model: info.task.id ? ["id", "agents", "scope", "state", "created", "started", "elapsed", "hits", "tokens", "cost"] : []
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 2
            Txt {
                text: modelData
                secondary: true
                size: 10
            }
            Txt {
                text: String(info.task[modelData] ?? "—") + (modelData === "elapsed" ? " ms" : modelData === "cost" ? " USD" : "")
                mono: true
                Layout.fillWidth: true
                size: 11
                wrapMode: Text.Wrap
            }
        }
    }
    Txt {
        text: desk.names[9]
        strong: true
        visible: !!info.task.id
    }
    Repeater {
        model: (s.task_info.evidence || []).slice(0, 32)
        GlassButton {
            text: modelData.name + "  ·  " + modelData.findings.length
            Layout.fillWidth: true
            onClicked: desk.act("open", "r:" + modelData.id)
        }
    }
    Txt {
        text: (s.task_info.log || []).slice(0, 20).join("\n")
        mono: true
        secondary: true
        Layout.fillWidth: true
        size: 11
        wrapMode: Text.Wrap
    }
}
