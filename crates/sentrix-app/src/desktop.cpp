#include "sentrix-app/src/desktop.h"
#include "sentrix/src/bridge.cxxqt.h"
#include <QQmlApplicationEngine>
#include <QQmlContext>
#include <QQuickStyle>
#include <QFontDatabase>
#include <QDir>
#include <QTimer>
#include <QIcon>
#include <QFileInfo>

QVariant PacketModel::data(const QModelIndex &i,int role) const {
    if (!i.isValid() || role!=Qt::DisplayRole) return {};
    return packet_cell(i.row(),i.column());
}
QVariant PacketModel::headerData(int n,Qt::Orientation o,int role) const {
    if(role!=Qt::DisplayRole) return {};
    static const QStringList names={"No.","Time","Source","Destination","Protocol","Length","Src Port","Dst Port","TTL","TCP Flags","Info","Analysis"};
    return o==Qt::Horizontal?names.value(n):QString::number(n+1);
}
void PacketModel::fields(const QVariantList &layers) {
    tree.clear();
    for(const auto &l:layers){
        auto layer=l.toMap();
        auto item=new QStandardItem(layer["title"].toString());
        item->setData(layer,Qt::UserRole+1);
        tree.appendRow(item);
        for(const auto &f:layer["fields"].toList()){
            auto field=f.toMap();
            auto child=new QStandardItem(field["title"].toString());
            child->setData(field,Qt::UserRole+1);
            item->appendRow(child);
        }
    }
}
int run_desktop(bool smoke, const QString &shots) {
    int argc=1;
    char name[]="SENTRIX";
    char *argv[]={name,nullptr};
    QGuiApplication app(argc,argv);
    app.setOrganizationName("Sentrix");
    app.setApplicationName("SENTRIX");
    if(!shots.isEmpty()) app.setApplicationName("SENTRIX-QA");
    else if(smoke) app.setApplicationName("SENTRIX-Smoke");
    app.setWindowIcon(QIcon(":/assets/logo.png"));
    QQuickStyle::setStyle("Basic");
    QDir fonts(":/assets/fonts");
    for(auto f:fonts.entryList({"*.ttf"})) QFontDatabase::addApplicationFont(fonts.filePath(f));
    QFont font("Be Vietnam Pro"); font.setPixelSize(13); app.setFont(font);
    Backend backend;
    PacketModel model;
    model.screenshotDir=shots;
    QQmlApplicationEngine engine;
    auto c=engine.rootContext();
    c->setContextProperty("backend",&backend);
    c->setContextProperty("packetModel",&model);
    c->setContextProperty("fieldModel",&model.tree);
    c->setContextProperty("qaDir",QDir::fromNativeSeparators(shots));
    c->setContextProperty("qaSize",shots.isEmpty()?QString():qEnvironmentVariable("SENTRIX_QA_SIZE"));
    c->setContextProperty("qaFixture",shots.isEmpty()?QString():qEnvironmentVariable("SENTRIX_TEST_IMPORT").section(QDir::listSeparator(),0,0));
    
    if(!shots.isEmpty() && QFile::exists("ui/Main.qml")) engine.load(QUrl::fromLocalFile(QFileInfo("ui/Main.qml").absoluteFilePath()));
    else engine.load(QUrl("qrc:/ui/Main.qml"));
    if(engine.rootObjects().isEmpty()) return 2;
    if(smoke) QTimer::singleShot(3500,&app,&QCoreApplication::quit);
    return app.exec();
}
