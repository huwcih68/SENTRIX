import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

GlassSurface {
    id: page
    frost: true
    clip: true
    tint: th.base
    ScrollView {
        id: scroll
        anchors.fill: parent
        anchors.margins: 16
        contentWidth: availableWidth
        clip: true
        ColumnLayout {
            width: scroll.availableWidth - 12
            spacing: 14
            Txt {
                text: desk.names[12]
                size: 22
                strong: true
            }
            Flow {
                Layout.fillWidth: true
                spacing: 12
                ToggleSwitch {
                    text: desk.trv("Giao diện sáng", "Light mode")
                    checked: s.light
                    onClicked: s.light = checked
                }
                ToggleSwitch {
                    text: desk.trv("Chuyển động", "Motion")
                    checked: s.motion
                    onClicked: s.motion = checked
                }
                ToggleSwitch {
                    text: "Tiếng Việt"
                    checked: s.vi
                    onClicked: s.vi = checked
                }
                ToggleSwitch {
                    text: desk.trv("Màu giao thức", "Protocol colors")
                    checked: prefs.colors
                    onClicked: prefs.colors = checked
                }
            }
            Flow {
                Layout.fillWidth: true
                spacing: 8
                ComboBoxControl {
                    model: ["Ultra Glass", "Balanced", "Performance"]
                    currentIndex: prefs.quality
                    onActivated: prefs.quality = currentIndex
                }
                ComboBoxControl {
                    model: ["Comfortable", "Compact", "Ultra Compact"]
                    currentIndex: prefs.density
                    onActivated: {
                        prefs.density = currentIndex;
                        prefs.rowHeight = 0;
                    }
                }
                ComboBoxControl {
                    model: ["Auto height", "24 px", "28 px", "32 px", "36 px", "40 px", "48 px"]
                    currentIndex: Math.max(0, model.indexOf(prefs.rowHeight + " px"))
                    onActivated: prefs.rowHeight = parseInt(currentText) || 0
                }
                ComboBoxControl {
                    model: ["11 pt", "12 pt", "13 pt", "14 pt", "15 pt", "16 pt"]
                    currentIndex: prefs.fontSize - 11
                    onActivated: prefs.fontSize = currentIndex + 11
                }
            }
            Rectangle {
                Layout.fillWidth: true
                height: 1
                color: th.line
            }
            Txt {
                text: desk.trv("Nhà cung cấp AI", "AI provider")
                size: 17
                strong: true
            }
            Flow {
                Layout.fillWidth: true
                spacing: 12
                ComboBoxControl {
                    model: ["Ollama", "LM Studio", "OpenAI", "Anthropic", "Gemini", "DeepSeek", "OpenAI-compatible", "Custom"]
                    currentIndex: Math.max(0, model.indexOf(s.provider))
                    onActivated: {
                        s.secret = "";
                        desk.act("preset", currentText);
                    }
                }
                ToggleSwitch {
                    text: desk.trv("Ngoại tuyến", "Offline")
                    checked: s.offline
                    onClicked: s.offline = checked
                }
                ToggleSwitch {
                    text: "Streaming"
                    checked: s.live
                    onClicked: s.live = checked
                }
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.endpoint
                placeholderText: "API endpoint"
                onTextEdited: s.endpoint = text
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.model_id
                placeholderText: "Model ID"
                onTextEdited: s.model_id = text
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.secret
                placeholderText: "API key  ·  OS vault"
                echoMode: TextInput.Password
                onTextEdited: s.secret = text
            }
            Txt {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                text: "Temperature / Max tokens / Context / Timeout (s) / Retries / Token budget"
                secondary: true
                size: 12
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.options
                onTextEdited: s.options = text
            }
            Txt {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                secondary: true
                size: 12
                text: desk.trv("Lượt/phút (0 = không giới hạn) / USD mỗi triệu token vào / ra. Bỏ cả hai giá nếu chưa biết.", "Requests/min (0 = unlimited) / USD per million input / output. Omit both prices if unknown.")
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.billing
                onTextEdited: s.billing = text
            }
            Flow {
                Layout.fillWidth: true
                spacing: 8
                GlassButton {
                    text: desk.trv("Lưu cài đặt", "Save settings")
                    primary: true
                    onClicked: desk.act("settings")
                }
                GlassButton {
                    text: desk.trv("Lấy danh sách model", "List models")
                    enabled: !s.offline && !s.busy
                    onClicked: desk.act("models")
                }
                GlassButton {
                    text: desk.trv("Xóa khóa", "Delete key")
                    onClicked: s.dialog = 15
                }
                ComboBoxControl {
                    visible: !!s.models
                    model: s.models.split("\n")
                    onActivated: s.model_id = currentText
                }
            }
            Txt {
                text: desk.trv("Ghi chú riêng của workspace", "Workspace notes")
                strong: true
                size: 16
            }
            TextArea {
                Layout.fillWidth: true
                Layout.preferredHeight: 110
                wrapMode: TextEdit.Wrap
                textFormat: TextEdit.PlainText
                text: s.memory
                color: th.ink
                onTextChanged: if (activeFocus)
                    s.memory = text
                background: Rectangle {
                    radius: 10
                    color: th.raised
                }
            }
            Txt {
                Layout.fillWidth: true
                text: "SENTRIX 0.2.0   ·   Rust / Qt Quick / CXX-Qt   ·   " + (desk.software ? "Software" : "RHI")
                secondary: true
                size: 11
            }
            GlassButton {
                text: desk.trv("Lưu ghi chú", "Save notes")
                onClicked: desk.act("note")
            }
        }
    }
}
