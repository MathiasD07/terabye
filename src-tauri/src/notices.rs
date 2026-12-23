//! What macOS shows after an automatic cleanup, and the history a click on it opens.
#![allow(unsafe_code)]

use std::sync::mpsc;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{Bool, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_foundation::{NSError, NSString};
use objc2_user_notifications::{
    UNAuthorizationOptions, UNMutableNotificationContent, UNNotification,
    UNNotificationPresentationOptions, UNNotificationRequest, UNNotificationResponse,
    UNUserNotificationCenter, UNUserNotificationCenterDelegate,
};
use tauri::WebviewWindow;
use tauri::ipc::Channel;

use crate::updates::bundle;

/// Without an answer from macOS after that, the automatic cleanup closes anyway.
const PATIENCE: Duration = Duration::from_secs(5);

struct Clicks {
    screen: Option<(WebviewWindow, Channel<()>)>,
    /// A click opened the app, and its screen is not there yet.
    waiting: bool,
}

static CLICKS: Mutex<Clicks> = Mutex::new(Clicks {
    screen: None,
    waiting: false,
});

fn clicks() -> MutexGuard<'static, Clicks> {
    CLICKS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn clicked() {
    let mut clicks = clicks();
    let Some((window, screen)) = &clicks.screen else {
        clicks.waiting = true;
        return;
    };
    let _ = window.unminimize();
    let _ = window.set_focus();
    let _ = screen.send(());
}

/// The screen is there: it hears about each click, the one that opened the app included.
#[tauri::command]
pub fn watch_notices(window: WebviewWindow, clicked: Channel<()>) {
    let mut clicks = clicks();
    if std::mem::take(&mut clicks.waiting) {
        let _ = clicked.send(());
    }
    clicks.screen = Some((window, clicked));
}

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "TerabyeListener"]
    pub struct Listener;

    unsafe impl NSObjectProtocol for Listener {}

    unsafe impl UNUserNotificationCenterDelegate for Listener {
        /// Without it, macOS shows nothing while the window is in front.
        #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
        fn present(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotification,
            done: &DynBlock<dyn Fn(UNNotificationPresentationOptions)>,
        ) {
            let banner = UNNotificationPresentationOptions::Banner;
            done.call((banner | UNNotificationPresentationOptions::List,));
        }

        #[unsafe(method(userNotificationCenter:didReceiveNotificationResponse:withCompletionHandler:))]
        fn receive(
            &self,
            _: &UNUserNotificationCenter,
            _: &UNNotificationResponse,
            done: &DynBlock<dyn Fn()>,
        ) {
            clicked();
            done.call(());
        }
    }
);

/// macOS refuses to give it to a program outside an app, as during development.
fn center() -> Option<Retained<UNUserNotificationCenter>> {
    bundle().map(|_| UNUserNotificationCenter::currentNotificationCenter())
}

/// Hears the clicks for as long as what it returns is kept. To call before the window opens.
pub fn listen() -> Option<Retained<Listener>> {
    let center = center()?;
    let listener: Retained<Listener> = unsafe { msg_send![Listener::alloc(), init] };
    center.setDelegate(Some(ProtocolObject::from_ref(&*listener)));
    Some(listener)
}

/// macOS asks the question once; later calls do nothing.
pub fn ask() {
    if let Some(center) = center() {
        let answer = RcBlock::new(|_: Bool, _: *mut NSError| {});
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert,
            &answer,
        );
    }
}

/// Shows it, and waits for macOS to have it: the program closes right after.
pub fn send(title: &str, text: &str) {
    let Some(center) = center() else { return };
    let content = UNMutableNotificationContent::new();
    content.setTitle(&NSString::from_str(title));
    content.setBody(&NSString::from_str(text));
    // The same name each time: a new one replaces the last.
    let name = NSString::from_str("cleanup");
    let request =
        UNNotificationRequest::requestWithIdentifier_content_trigger(&name, &content, None);
    let (done, wait) = mpsc::channel();
    let answer = RcBlock::new(move |_: *mut NSError| {
        let _ = done.send(());
    });
    center.addNotificationRequest_withCompletionHandler(&request, Some(&answer));
    let _ = wait.recv_timeout(PATIENCE);
}
