import QtQuick
import QtQuick.Effects

Rectangle {
    id: pane
    property bool frost: false
    property bool floating: false
    property color tint: th.surface
    property real strength: floating ? 0.94 : 0.84
    radius: th.space.panel
    color: th.solid ? tint : Qt.alpha(tint, strength)
    border.color: th.solid ? th.line : Qt.alpha(th.ink, s.light ? 0.13 : 0.105)
    layer.enabled: floating && !th.solid
    layer.effect: MultiEffect {
        shadowEnabled: true
        shadowBlur: 0.9
        shadowOpacity: 0.34
        shadowVerticalOffset: 8
    }
    HoverHandler {
        id: pointer
        blocking: false
    }
    Loader {
        anchors.fill: parent
        anchors.margins: 1
        active: pane.frost && !th.solid && pane.visible
        sourceComponent: Component {
            Item {
                ShaderEffectSource {
                    id: sample
                    anchors.fill: parent
                    sourceItem: wallpaper
                    sourceRect: Qt.rect(pane.x + pane.mapToItem(wallpaper, 0, 0).x - pane.x, pane.y + pane.mapToItem(wallpaper, 0, 0).y - pane.y, width, height)
                    textureSize: Qt.size(Math.max(1, width / 2), Math.max(1, height / 2))
                    live: false
                    visible: false
                    onSourceRectChanged: scheduleUpdate()
                    Connections {
                        target: s
                        function onLightChanged() {
                            sample.scheduleUpdate();
                        }
                    }
                }
                MultiEffect {
                    anchors.fill: parent
                    source: sample
                    blurEnabled: true
                    blur: th.ultra ? 0.75 : 0.32
                    blurMax: 24
                    autoPaddingEnabled: false
                    opacity: 0.18
                }
                ShaderEffect {
                    anchors.fill: parent
                    visible: th.ultra
                    property variant source: sample
                    property vector2d cursor: Qt.vector2d(pointer.point.position.x / Math.max(1, width), pointer.point.position.y / Math.max(1, height))
                    property real intensity: pointer.hovered ? 0.22 : 0.085
                    fragmentShader: "qrc:/ui/shaders/glass.frag.qsb"
                    Behavior on intensity {
                        NumberAnimation {
                            duration: th.motion.hover
                        }
                    }
                }
            }
        }
    }
    Rectangle {
        visible: !th.solid
        anchors.fill: parent
        radius: pane.radius
        gradient: Gradient {
            GradientStop {
                position: 0
                color: Qt.alpha(th.white, s.light ? 0.28 : 0.046)
            }
            GradientStop {
                position: 0.45
                color: "transparent"
            }
            GradientStop {
                position: 1
                color: Qt.alpha(th.black, 0.035)
            }
        }
    }
}
