use cxx_qt_lib::QString;
#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("sentrix-app/src/desktop.h");
        fn run_desktop(smoke: bool, shots: &QString) -> i32;
    }
    extern "Rust" {
        fn packet_cell(row: i32, col: i32) -> QString;
    }
    extern "RustQt" {
        #[qobject]
        type Backend = super::BackendRust;
        #[qinvokable]
        fn dispatch(self: &Backend, data: &QString);
        #[qinvokable]
        fn poll(self: &Backend) -> QString;
        #[qinvokable]
        fn validate(self: &Backend, expr: &QString) -> QString;
        #[qinvokable]
        fn cell(self: &Backend, row: i32, col: i32) -> QString;
    }
}
#[derive(Default)]
pub struct BackendRust;
impl ffi::Backend {
    fn dispatch(&self, data: &QString) {
        super::dispatch(&data.to_string());
    }
    fn poll(&self) -> QString {
        QString::from(&super::poll())
    }
    fn validate(&self, expr: &QString) -> QString {
        QString::from(&crate::filter::validate(&expr.to_string()))
    }
    fn cell(&self, row: i32, col: i32) -> QString {
        packet_cell(row, col)
    }
}
fn packet_cell(row: i32, col: i32) -> QString {
    QString::from(&crate::packets::cell(row, col))
}
