import QtQuick
import QtQuick.Layouts
import QtQuick.Controls
import "../controls"
import "../glass"

Rectangle {
    id: page
    radius: th.space.panel
    color: th.base
    border.color: th.line
    property bool small: width < 790
    RowLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12
        ColumnLayout {
            visible: !page.small
            Layout.preferredWidth: 178
            Layout.fillHeight: true
            spacing: 8
            GlassButton {
                text: desk.trv("Hội thoại mới", "New chat")
                glyph: "plus"
                Layout.fillWidth: true
                onClicked: desk.act("new-chat")
            }
            Repeater {
                model: [8, 9, 2]
                GlassButton {
                    plain: true
                    glyph: desk.icons[modelData]
                    text: desk.names[modelData]
                    Layout.fillWidth: true
                    onClicked: desk.go(modelData)
                }
            }
            Txt {
                secondary: true
                size: 11
                text: desk.trv("HỘI THOẠI", "CONVERSATIONS")
                font.letterSpacing: 1
            }
            ListView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                model: s.threads
                delegate: GlassButton {
                    width: ListView.view.width
                    plain: true
                    active: !!modelData.hint
                    text: (modelData.tag ? "•  " : "") + modelData.title
                    onClicked: desk.act("thread", modelData.key)
                }
            }
        }
        Rectangle {
            visible: !page.small
            width: 1
            Layout.fillHeight: true
            color: th.line
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            Layout.fillHeight: true
            spacing: 10
            RowLayout {
                Layout.fillWidth: true
                Txt {
                    Layout.fillWidth: true
                    size: 16
                    strong: true
                    text: s.chat_title || desk.names[1]
                }
                IconButton {
                    glyph: "history"
                    tip: "Conversations"
                    onClicked: s.dialog = 3
                }
                IconButton {
                    glyph: "plus"
                    tip: "Ctrl+N"
                    onClicked: desk.act("new-chat")
                }
                IconButton {
                    glyph: "files"
                    tip: "Copy"
                    onClicked: packetModel.copy(s.conversation)
                }
                IconButton {
                    glyph: "refresh-cw"
                    enabled: !!s.conversation && !s.busy
                    tip: "Regenerate"
                    onClicked: desk.act("retry")
                }
                IconButton {
                    glyph: "chevron-down"
                    onClicked: options.popup()
                    GlassMenu {
                        id: options
                        Menu {
                            title: desk.trv("Thử lại qua nhà cung cấp khác", "Retry with another provider")
                            enabled: !s.offline && !s.busy && !!s.conversation
                            Repeater {
                                model: ["Ollama", "LM Studio", "OpenAI", "Anthropic", "Gemini", "DeepSeek", "OpenAI-compatible", "Custom"]
                                MenuItem {
                                    text: modelData
                                    onTriggered: desk.act("fallback", modelData)
                                }
                            }
                        }
                        Action {
                            text: desk.trv("Đổi tên", "Rename")
                            onTriggered: {
                                s.draft = s.chat_title;
                                s.dialog = 6;
                            }
                        }
                        Action {
                            text: desk.trv("Ghim / Bỏ ghim", "Pin / Unpin")
                            onTriggered: desk.act("pin")
                        }
                        Action {
                            text: desk.trv("Xuất hội thoại", "Export chat")
                            onTriggered: desk.act("chat-export")
                        }
                        Action {
                            text: desk.trv("Xóa hội thoại", "Delete chat")
                            onTriggered: s.dialog = 10
                        }
                    }
                }
            }
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true
                Column {
                    visible: !s.conversation && parent.height > 90
                    anchors.centerIn: parent
                    spacing: 10
                    Image {
                        anchors.horizontalCenter: parent.horizontalCenter
                        source: "qrc:/assets/logo.svg"
                        sourceSize: Qt.size(42, 42)
                    }
                    Txt {
                        anchors.horizontalCenter: parent.horizontalCenter
                        size: 19
                        strong: true
                        text: desk.trv("Bạn muốn phân tích gì?", "What would you like to analyze?")
                    }
                    Txt {
                        visible: parent.parent.height > 130
                        anchors.horizontalCenter: parent.horizontalCenter
                        text: s.offline ? desk.trv("AI đang tắt. Chọn nhà cung cấp trong Cài đặt.", "AI is offline. Choose a provider in Settings.") : s.routeLabel
                        secondary: true
                        size: 12
                    }
                }
                ScrollView {
                    anchors.fill: parent
                    clip: true
                    visible: !!s.conversation
                    TextArea {
                        readOnly: true
                        selectByMouse: true
                        wrapMode: TextEdit.Wrap
                        color: th.ink
                        font.pixelSize: 14
                        font.family: th.type.ui
                        textFormat: TextEdit.MarkdownText
                        text: s.conversation.replace(/</g, "&lt;").replace(/!\[/g, "\\![").replace(/^(YOU|SENTRIX · AI)$/gm, "**$1**\n")
                        onTextChanged: cursorPosition = length
                    }
                }
            }
            RowLayout {
                visible: s.busy
                Layout.fillWidth: true
                BusyIndicator {
                    running: s.busy
                    implicitWidth: 22
                    implicitHeight: 22
                }
                Txt {
                    text: s.activity
                    secondary: true
                    size: 12
                    Layout.fillWidth: true
                }
            }
            GlassSurface {
                frost: true
                radius: th.space.card
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(190, Math.max(94, question.contentHeight + 72))
                ColumnLayout {
                    anchors.fill: parent
                    anchors.margins: 10
                    spacing: 4
                    ScrollView {
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        TextArea {
                            id: question
                            text: s.question
                            onTextChanged: if (activeFocus)
                                s.question = text
                            textFormat: TextEdit.PlainText
                            color: th.ink
                            placeholderTextColor: th.muted
                            wrapMode: TextEdit.Wrap
                            selectByMouse: true
                            placeholderText: desk.trv("Nhập câu hỏi hoặc thả tệp để lập chỉ mục…", "Ask a question or drop files to index…")
                        }
                    }
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 6
                        IconButton {
                            glyph: "paperclip"
                            tip: desk.trv("Nhập vào kho tri thức", "Import into knowledge base")
                            onClicked: desk.act("import")
                        }
                        ComboBoxControl {
                            model: s.roles
                            currentIndex: Math.max(0, s.roles.indexOf(s.role))
                            onActivated: s.role = currentText
                            Layout.preferredWidth: Math.min(175, page.width * 0.26)
                            Layout.minimumWidth: 88
                        }
                        GlassButton {
                            visible: page.width > 530
                            plain: true
                            text: s.route.model || "Model"
                            tip: s.routeLabel
                            Layout.maximumWidth: 135
                            onClicked: desk.go(12)
                        }
                        Item {
                            Layout.fillWidth: true
                        }
                        GlassButton {
                            active: s.rag
                            text: "RAG"
                            tip: desk.trv("Tra cứu kho tri thức", "Retrieve evidence")
                            onClicked: s.rag = !s.rag
                        }
                        GlassButton {
                            primary: true
                            glyph: s.busy ? "square" : "send-horizontal"
                            tip: s.busy ? "Stop" : "Ctrl+Enter"
                            onClicked: if (s.busy)
                                desk.act("cancel")
                            else if (s.offline)
                                desk.go(12)
                            else
                                desk.act("send", s.question)
                        }
                    }
                }
            }
        }
    }
}
