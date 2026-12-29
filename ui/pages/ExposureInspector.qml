import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../controls"
import "../glass"

ScrollView {
    id:panel
    required property var page
    property var entry:page.current||({})
    readonly property string ip:entry.IP||""
    clip:true
    contentWidth:availableWidth
    onEntryChanged:{
        const v=page.opts[ip]||{}
        tags.text=v.tags||entry.Tags||""
        notes.text=v.notes||entry.Notes||""
        allowed.text=v.allowed||""
        defaults.text=page.opts.allowed||""
    }
    ColumnLayout {
        width:panel.availableWidth-26;x:13;spacing:10
        Item {implicitHeight:2}
        Txt {Layout.fillWidth:true;strong:true;size:16;wrapMode:Text.WrapAnywhere;text:panel.ip||panel.entry.Source||"Network Exposure"}
        Txt {Layout.fillWidth:true;secondary:true;size:11;wrapMode:Text.WrapAnywhere;text:panel.entry.id||"Select a row or a node to inspect its source."}
        RowLayout {
            visible:!!panel.entry.id
            GlassButton {text:"Evidence";glyph:"folder-lock";onClicked:desk.act("open","r:"+panel.entry.id)}
            GlassButton {visible:!!panel.entry.Packet;text:"#"+(panel.entry.Packet||"");primary:true;onClicked:page.inspectPacket(panel.entry)}
        }
        Flow {
            visible:!!panel.ip;Layout.fillWidth:true;spacing:5
            GlassButton {text:"Asset";onClicked:page.related(1,panel.ip)}
            GlassButton {text:"Ports";onClicked:page.related(2,panel.ip)}
            GlassButton {text:"Traffic";onClicked:page.related(5,panel.ip)}
            GlassButton {text:"Findings";onClicked:page.related(7,panel.ip)}
        }
        Rectangle {Layout.fillWidth:true;height:1;color:th.line}
        Repeater {
            model:Object.keys(panel.entry).filter(k=>!["field","id","IP","Timeline","findingId","capture","BeforeSources","AfterSources"].includes(k)&&(!["Packet","Line"].includes(k)||panel.entry[k]))
            ColumnLayout {
                Layout.fillWidth:true;spacing:2
                Txt {text:modelData;size:10;strong:true;secondary:true}
                Txt {
                    Layout.fillWidth:true;mono:true;size:12;wrapMode:Text.WrapAnywhere
                    text:String(panel.entry[modelData]??"")||"Unknown"
                    color:text==="Unknown"?th.muted:page.colorFor(text)
                }
            }
        }
        Repeater {
            model:(panel.entry.BeforeSources||[]).concat(panel.entry.AfterSources||[])
            GlassButton {
                Layout.fillWidth:true
                text:(index<(panel.entry.BeforeSources||[]).length?"A · ":"B · ")+(page.choices.find(v=>v.id===modelData)?.name||modelData)
                onClicked:desk.act("open","r:"+modelData)
            }
        }
        Txt {visible:!!panel.entry.Timeline;text:"Asset timeline";strong:true}
        Repeater {
            model:panel.entry.Timeline||[]
            GlassButton {Layout.fillWidth:true;text:(modelData.first||"Unknown").slice(0,10)+"  ·  "+modelData.source;tip:modelData.id;onClicked:desk.act("open","r:"+modelData.id)}
        }
        Rectangle {Layout.fillWidth:true;height:1;color:th.line}
        Txt {text:"Allowed services";strong:true}
        GlassInput {id:defaults;Layout.fillWidth:true;placeholderText:"Workspace · http, dns, tls"}
        GlassInput {id:allowed;visible:!!panel.ip;Layout.fillWidth:true;placeholderText:"Asset override"}
        GlassInput {id:tags;visible:!!panel.ip;Layout.fillWidth:true;placeholderText:"Tags"}
        GlassInput {id:notes;visible:!!panel.ip;Layout.fillWidth:true;placeholderText:"Notes"}
        GlassButton {
            Layout.fillWidth:true;primary:true;text:"Save"
            onClicked:{
                desk.act("exposure-prefs",JSON.stringify({ip:panel.ip,workspace:defaults.text,tags:tags.text,notes:notes.text,allowed:allowed.text}))
                page.refresh()
            }
        }
        Item {implicitHeight:10}
    }
}
