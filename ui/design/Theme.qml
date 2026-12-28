import QtQuick

Colors {
    light: s.light
    readonly property Typography type: Typography {}
    readonly property Motion motion: Motion {
        reduced: !s.motion || th.solid || desk.minimized
    }
    readonly property Spacing space: Spacing {
        compact: prefs.density > 0
    }
    readonly property bool solid: desk.software || prefs.quality === 2 || desk.minimized || desk.overloaded
    readonly property bool ultra: !solid && prefs.quality === 0
    readonly property int rowHeight: prefs.rowHeight || [36, 28, 22][prefs.density]
    Behavior on base {
        ColorAnimation {
            duration: th.motion.theme
        }
    }
    Behavior on surface {
        ColorAnimation {
            duration: th.motion.theme
        }
    }
    Behavior on raised {
        ColorAnimation {
            duration: th.motion.theme
        }
    }
    Behavior on accent {
        ColorAnimation {
            duration: th.motion.theme
        }
    }
}
