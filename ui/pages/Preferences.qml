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
    readonly property bool checkedRoute: s.provider_check.route === s.providerRoute && s.provider_check.endpoint === s.endpoint.trim()
    readonly property var meter: {
        let result = { runs: 0, failed: 0, tokens: 0, estimated: false, priced: 0, usd: 0 };
        for (let run of s.agent_runs) {
            if (run.provider !== s.providerRoute)
                continue;
            result.runs++;
            if (!run.ok)
                result.failed++;
            if (run.usage) {
                result.tokens += run.usage.input + run.usage.output;
                result.estimated = result.estimated || run.usage.estimated;
            }
            if (typeof run.usd === "number") {
                result.usd += run.usd;
                result.priced++;
            }
        }
        return result;
    }
    function clearCheck() {
        s.models = "";
        s.provider_check = {};
    }
    function chooseModel(value) {
        if (s.model_id && s.model_id !== value)
            s.billing = s.billing.split("/")[0].trim();
        s.model_id = value;
    }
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
                    enabled: !s.busy
                    currentIndex: Math.max(0, model.indexOf(s.provider))
                    onActivated: {
                        s.secret = "";
                        desk.act("preset", currentText);
                    }
                }
                ComboBoxControl {
                    enabled: !s.busy
                    model: Array.from({length: 8}, (_, i) => desk.trv("Hồ sơ ", "Profile ") + (i + 1) + (s.provider_routes.includes(s.provider + (i ? " #" + (i + 1) : "")) ? "  ✓" : ""))
                    currentIndex: s.provider_slot
                    onActivated: {
                        s.secret = "";
                        desk.act("provider-slot", currentIndex);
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
                enabled: !s.busy
                text: s.endpoint
                placeholderText: "API endpoint"
                onTextEdited: {
                    s.secret = "";
                    page.clearCheck();
                    s.endpoint = text;
                }
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.model_id
                placeholderText: "Model ID"
                onTextEdited: page.chooseModel(text)
            }
            GlassInput {
                Layout.fillWidth: true
                text: s.secret
                enabled: !s.busy
                placeholderText: "API key  ·  OS vault"
                echoMode: TextInput.Password
                onTextEdited: {
                    page.clearCheck();
                    s.secret = text;
                }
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
                    text: desk.trv("Lưu làm mặc định", "Save as default")
                    enabled: !s.busy
                    primary: true
                    onClicked: desk.act("settings")
                }
                GlassButton {
                    text: desk.trv("Thử kết nối và lấy model", "Test connection and list models")
                    enabled: !s.offline && !s.busy
                    onClicked: desk.act("models")
                }
                GlassButton {
                    text: desk.trv("Xóa khóa", "Delete key")
                    enabled: !s.busy
                    onClicked: s.dialog = 15
                }
                ComboBoxControl {
                    visible: page.checkedRoute && !!s.models
                    model: s.models.split("\n")
                    onActivated: page.chooseModel(currentText)
                }
            }
            Txt {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                secondary: true
                size: 12
                text: s.offline ? desk.trv("Ngoại tuyến", "Offline") : !page.checkedRoute ? desk.trv("Chưa kiểm tra. Thử kết nối chỉ đọc danh sách model và không lưu thay đổi.", "Untested. Checking only reads the model list and leaves settings unchanged.") : (s.provider_check.ok ? desk.trv("Đã kết nối", "Connected") + "  ·  " + (s.models ? s.models.split("\n").length : 0) + " models" : s.provider_check.error) + "  ·  " + s.provider_check.ms + " ms"
            }
            Txt {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                size: 12
                text: s.providerRoute + desk.trv(" trong 200 lượt gần nhất", " in the last 200 runs") + "  ·  " + page.meter.runs + desk.trv(" lượt, ", " runs, ") + page.meter.failed + desk.trv(" lỗi", " failed") + "  ·  " + (page.meter.estimated ? "≈ " : "") + page.meter.tokens + " tokens  ·  " + (page.meter.priced ? "≈ " + page.meter.usd.toFixed(6) + " USD (" + page.meter.priced + "/" + page.meter.runs + ")" : desk.trv("Chưa có chi phí", "Cost unavailable"))
            }
            Txt {
                strong: true
                text: desk.trv("Mô hình theo tác nhân", "Agent models")
            }
            Flow {
                Layout.fillWidth: true
                spacing: 8
                ComboBoxControl {
                    id: agent
                    model: s.builtin_roles
                    implicitWidth: 190
                }
                ComboBoxControl {
                    id: routing
                    implicitWidth: 220
                    model: [desk.trv("Mặc định", "Default")].concat(s.provider_routes)
                    currentIndex: Math.max(0, model.indexOf(s.agent_meta[agent.currentText]?.provider || ""))
                }
                GlassButton {
                    text: desk.trv("Áp dụng", "Apply")
                    enabled: !!agent.currentText && !s.busy
                    onClicked: desk.act("assign-route", JSON.stringify([agent.currentText, routing.currentIndex > 0 ? routing.currentText : ""]))
                }
            }
            Txt {
                Layout.fillWidth: true
                secondary: true
                wrapMode: Text.Wrap
                size: 12
                readonly property var saved: s.agent_meta[agent.currentText] || s.agent_meta[""] || ({})
                text: desk.trv("Đang dùng khi chọn trực tiếp", "Active when selected directly") + "  ·  " + (saved.provider || "—") + "  ·  " + (saved.model || "—")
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
