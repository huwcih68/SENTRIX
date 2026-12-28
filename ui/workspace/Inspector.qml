import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../glass"
import "../controls"
import "../charts"
import "../data"

ScrollView {
    id: scroll
    clip: true
    contentWidth: availableWidth
    ColumnLayout {
        width: scroll.availableWidth
        spacing: 14
        Item {
            implicitHeight: 2
        }
        TaskInfo {
            visible: s.page === 14
            Layout.fillWidth: true
            Layout.leftMargin: 14
            Layout.rightMargin: 14
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.leftMargin: 16
            Layout.rightMargin: 16
            spacing: 12
            visible: s.page !== 2 && s.page !== 3 && s.page !== 1 && s.page !== 13 && s.page !== 14
            Txt {
                text: desk.trv("Mức độ phát hiện", "Finding severity")
                strong: true
                size: 13
            }
            Ring {
                Layout.alignment: Qt.AlignHCenter
                Layout.preferredHeight: Math.min(162, scroll.height * 0.26)
                Layout.preferredWidth: height
            }
            Repeater {
                model: ["Critical", "High", "Medium", "Low", "Informational"]
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 9
                    Rectangle {
                        width: 8
                        height: 8
                        radius: 3
                        color: th.severities[index]
                    }
                    Txt {
                        text: modelData
                        secondary: true
                        size: 12
                        Layout.fillWidth: true
                    }
                    Txt {
                        text: s.counts[index + 4]
                        mono: true
                        size: 12
                    }
                }
            }
        }
        ColumnLayout {
            id: agentsPanel
            visible: s.page === 2
            Layout.fillWidth: true
            Layout.leftMargin: 16
            Layout.rightMargin: 16
            spacing: 12
            property var runs: s.agent_runs.filter(r => r.agent === s.role)
            property var assigned: s.tasks.filter(t => t.agents.includes(s.role))
            property var current: assigned.filter(t => ["Running", "Queued", "Paused"].includes(t.state))
            property var meta: s.agent_meta[s.role] || {}
            RowLayout {
                Layout.fillWidth: true
                Glyph {
                    name: agentsPanel.meta.avatar || "workflow"
                    color: th.active
                }
                Txt {
                    text: s.role
                    strong: true
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                }
            }
            Txt {
                Layout.fillWidth: true
                mono: true
                wrapMode: Text.Wrap
                text: s.routeLabel
                secondary: true
                size: 11
            }
            StatusBadge {
                text: agentsPanel.current.length ? agentsPanel.current[0].state : desk.trv("Đang chờ", "Idle")
            }
            Repeater {
                model: agentsPanel.current
                GlassButton {
                    Layout.fillWidth: true
                    text: modelData.name
                    onClicked: {
                        let k = modelData.id;
                        desk.go(14);
                        desk.act("review", JSON.stringify({
                            action: "list",
                            id: k
                        }));
                    }
                }
            }
            Txt {
                Layout.fillWidth: true
                text: desk.trv("Tác vụ hoàn thành", "Completed tasks") + "    " + agentsPanel.assigned.filter(t => t.state === "Completed").length
            }
            Txt {
                Layout.fillWidth: true
                text: desk.trv("Lịch sử AI gần đây", "Recent AI history")
                strong: true
            }
            Txt {
                Layout.fillWidth: true
                size: 12
                text: agentsPanel.runs.reduce((a, b) => a + (b.usage?.input || 0) + (b.usage?.output || 0), 0) + " tokens   ·   " + agentsPanel.runs.filter(r => !r.ok).length + " errors"
                mono: true
            }
            Repeater {
                model: agentsPanel.runs.slice(0, 10)
                Txt {
                    Layout.fillWidth: true
                    size: 11
                    wrapMode: Text.Wrap
                    mono: true
                    color: modelData.ok ? th.muted : th.warn
                    text: modelData.at.slice(0, 19) + " UTC\n" + modelData.provider + " · " + (modelData.ok ? "OK" : "Error") + " · " + modelData.ms + " ms" + (modelData.usd != null ? " · ≈ " + modelData.usd.toFixed(6) + " USD" : "")
                }
            }
            GlassButton {
                Layout.fillWidth: true
                glyph: "messages-square"
                text: desk.names[1]
                onClicked: desk.go(1)
            }
        }
        ColumnLayout {
            visible: s.page === 3
            Layout.fillWidth: true
            Layout.leftMargin: 16
            Layout.rightMargin: 16
            spacing: 12
            Txt {
                text: desk.packet.no ? "Frame  #" + desk.packet.no : desk.trv("Chọn một gói tin", "Select a packet")
                strong: true
                size: 17
                Layout.fillWidth: true
            }
            StatusBadge {
                visible: !!desk.packet.status
                text: desk.packet.status || ""
                tone: desk.packet.status === "Decoded" ? th.accent : th.warn
            }
            Repeater {
                model: desk.packet.no ? ["Source", "Destination", "Protocol", "Length", "Comment"] : []
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 4
                    Txt {
                        text: modelData
                        secondary: true
                        size: 11
                    }
                    Txt {
                        text: [desk.packet.src, desk.packet.dst, desk.packet.protocol, desk.packet.bytes + " B", desk.comments[desk.packet.no]][index] || "—"
                        mono: true
                        size: 12
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                    }
                }
            }
            Repeater {
                model: s.related.filter(f => f.no === desk.packet.no)
                GlassButton {
                    Layout.fillWidth: true
                    text: modelData.title
                    glyph: "shield-alert"
                    tip: modelData.title
                    onClicked: desk.act("open", "f:" + modelData.id)
                }
            }
            Txt {
                Layout.fillWidth: true
                wrapMode: Text.Wrap
                secondary: true
                size: 12
                text: desk.trv("Chỉ thêm tóm tắt vào bản nháp. Duyệt trước khi gửi đến AI đám mây.", "Only the summary is added to a draft. Review before sending to cloud AI.")
            }
            GlassButton {
                glyph: "messages-square"
                text: desk.trv("Giải thích với AI", "Explain with AI")
                enabled: !!desk.packet.no
                Layout.fillWidth: true
                onClicked: desk.sendContext(desk.trv("Giải thích cấu trúc, bất thường, độ tin cậy và biện pháp phòng thủ cho gói tin này: ", "Explain structure, anomalies, confidence and defenses for this frame: ") + desk.packet.summary)
            }
        }
        ColumnLayout {
            visible: s.page === 13
            Layout.fillWidth: true
            Layout.leftMargin: 16
            Layout.rightMargin: 16
            spacing: 10
            Txt {
                text: desk.node.kind || "Endpoint"
                strong: true
            }
            Repeater {
                model: Object.keys(desk.node || {})
                ColumnLayout {
                    Layout.fillWidth: true
                    Txt {
                        text: modelData
                        secondary: true
                        size: 11
                    }
                    Txt {
                        text: String(desk.node[modelData] || "—")
                        Layout.fillWidth: true
                        wrapMode: Text.Wrap
                        mono: true
                        size: 12
                    }
                }
            }
            GlassButton {
                visible: !!desk.node.key
                text: desk.trv("Mở nguồn", "Open record")
                onClicked: desk.act("open", desk.node.key)
            }
            GlassButton {
                visible: desk.node.kind === "task"
                text: desk.names[14]
                onClicked: {
                    let id = desk.node.ip;
                    desk.go(14);
                    desk.act("review", JSON.stringify({
                        action: "list",
                        id: id
                    }));
                }
            }
            GlassButton {
                visible: !!desk.node.ip && !desk.node.kind
                text: desk.trv("Lọc địa chỉ", "Filter address")
                onClicked: {
                    desk.go(3);
                    desk.filterPackets("ip.addr == " + desk.node.ip);
                }
            }
        }
        ColumnLayout {
            visible: s.page === 1
            Layout.leftMargin: 16
            Layout.rightMargin: 16
            Layout.fillWidth: true
            Txt {
                text: s.role
                strong: true
                size: 15
                Layout.fillWidth: true
            }
            Txt {
                text: s.routeLabel
                mono: true
                secondary: true
                size: 11
                Layout.fillWidth: true
                wrapMode: Text.Wrap
            }
            Repeater {
                model: (s.role === "Orchestrator" || s.route.orchestrator) ? ["Question", "Specialist", "Review", "Answer"] : ["Question", "Specialist", "Answer"]
                RowLayout {
                    spacing: 12
                    Rectangle {
                        width: 8
                        height: 8
                        radius: 4
                        color: s.busy && s.flow.includes(modelData) ? th.accent : th.muted
                    }
                    Txt {
                        text: modelData
                        size: 12
                        secondary: true
                    }
                }
            }
            Txt {
                text: s.flow || s.activity
                wrapMode: Text.Wrap
                Layout.fillWidth: true
                color: th.active
                size: 12
            }
            Txt {
                text: s.usage
                visible: !!text
                Layout.fillWidth: true
                mono: true
                size: 11
                wrapMode: Text.Wrap
            }
            Txt {
                text: "Token budget   " + (s.route.budget || "—")
                mono: true
                size: 11
            }
        }
        Rectangle {
            height: 1
            color: th.line
            Layout.fillWidth: true
        }
        ColumnLayout {
            Layout.leftMargin: 16
            Layout.rightMargin: 16
            Layout.fillWidth: true
            spacing: 10
            RowLayout {
                Layout.fillWidth: true
                Txt {
                    text: desk.trv("Hoạt động gần đây", "Recent activity")
                    strong: true
                    Layout.fillWidth: true
                }
                IconButton {
                    glyph: "arrow-up-right"
                    onClicked: desk.go(11)
                }
            }
            Repeater {
                model: s.log ? s.log.split("\n\n").slice(0, 6) : []
                RowLayout {
                    spacing: 10
                    Layout.fillWidth: true
                    Glyph {
                        extent: 14
                        name: modelData.includes("Failed") ? "triangle-alert" : "circle-check"
                        color: modelData.includes("Failed") ? th.warn : th.accent
                        Layout.alignment: Qt.AlignTop
                    }
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 3
                        Txt {
                            text: modelData.slice(20).replace(/^[.0-9Z:+ -]+/, "")
                            size: 12
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                            maximumLineCount: 2
                        }
                        Txt {
                            text: modelData.slice(0, 19)
                            size: 10
                            mono: true
                            secondary: true
                            Layout.fillWidth: true
                        }
                    }
                }
            }
            Txt {
                visible: !s.log
                text: desk.trv("Chưa có sự kiện", "No events yet")
                secondary: true
                size: 12
            }
        }
        Item {
            height: 8
        }
    }
}
