import QtQuick

QtObject {
    property var exposure: ({})
    property bool example: false
    property bool synthetic: false
    property var preview: []
    property real progress: 0
    property bool capture_record: false
    property string billing: "0"
    readonly property var route: agent_meta[role] || agent_meta[""] || ({})
    readonly property string routeLabel: (route.provider || "—") + "  ·  " + (route.model || "—")
    property var agent_meta: ({})
    property var agent_runs: []
    property var tasks: []
    property var task_info: ({})
    property var agent_config: ({})
    property var related: []
    property var relations: []
    property var activity_log: []
    property string usage: ""
    property int source_start: 0
    property int source_end: 0
    property string activity: ""
    property string base_role: ""
    property string chat_title: ""
    property string conversation: ""
    property string cpu: ""
    property string current_status: ""
    property string custom_model: ""
    property string detail: ""
    property string detail_title: ""
    property string draft: ""
    property string embedding: ""
    property string endpoint: ""
    property string filter: ""
    property string flow: ""
    property string log: ""
    property string memory: ""
    property string model: ""
    property string model_id: ""
    property string models: ""
    property string notice: ""
    property string options: ""
    property string profile_id: ""
    property string prompt: ""
    property string provider: ""
    property int provider_slot: 0
    property var provider_routes: []
    property var provider_check: ({})
    property var builtin_roles: []
    readonly property string providerRoute: provider + (provider_slot ? " #" + (provider_slot + 1) : "")
    property string query: ""
    property string question: ""
    property string ram: ""
    property string role: ""
    property string secret: ""
    property string workspace: ""
    property bool batch: false
    property bool bottom: false
    property bool busy: false
    property bool light: false
    property bool live: false
    property bool motion: true
    property bool offline: true
    property bool panel: true
    property bool paused: false
    property bool rag: false
    property bool semantic: false
    property bool slim: false
    property bool vi: true
    property int dialog: 0
    property int offset: 0
    property int page: 0
    property int total: 0
    property int workspace_count: 0
    property var rows: []
    property var threads: []
    property var spaces: []
    property var roles: []
    property var counts: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    property var samples: []
}
