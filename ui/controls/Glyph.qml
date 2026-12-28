import QtQuick
import QtQuick.Controls.impl

IconImage {
    property int extent: 17
    width: extent
    height: extent
    sourceSize: Qt.size(extent, extent)
    source: name ? "qrc:/assets/icons/" + name + ".svg" : ""
    color: th.muted
    fillMode: Image.PreserveAspectFit
}
