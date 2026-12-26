use std::sync::Arc;

use wayland_protocols_experimental::input_method::v1::server::{
    xx_input_method_manager_v2::XxInputMethodManagerV2, xx_input_method_v1::XxInputMethodV1,
    xx_input_popup_positioner_v1::XxInputPopupPositionerV1, xx_input_popup_surface_v2::XxInputPopupSurfaceV2,
};
use wayland_protocols_experimental::keyboard_filter::v3::server::xx_keyboard_filter_manager_v1::XxKeyboardFilterManagerV1;
use wayland_protocols_misc::zwp_input_method_v2::server::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2, zwp_input_method_v2::ZwpInputMethodV2,
};
use wayland_server::{Client, Dispatch, DisplayHandle, GlobalDispatch};

use crate::{
    input::SeatHandler,
    wayland::{
        GlobalData,
        keyboard_filter::{KeyboardFilterManagerGlobalData, KeyboardFilterManagerState, KeyboardFilterManagerUserData},
    },
};

use super::{
    v2::{InputMethodManagerState as V2Manager, InputMethodUserData as V2UserData},
    v3::{
        InputMethodManagerState as V3Manager, InputMethodPopupSurfaceUserData,
        InputMethodUserData as V3UserData, PositionerUserData,
    },
};

/// Data associated with an input method manager global.
#[allow(missing_debug_implementations)]
pub struct InputMethodManagerGlobalData {
    pub(crate) filter: Arc<dyn for<'c> Fn(&'c Client) -> bool + Send + Sync>,
}

impl InputMethodManagerGlobalData {
    pub(crate) fn new(filter: Arc<dyn for<'c> Fn(&'c Client) -> bool + Send + Sync>) -> Self {
        Self { filter }
    }
}

/// Wrapper that sets up all input-method manager globals smithay supports.
///
/// Call [`Self::new`] or [`Self::new_with_keyboard_filter`] once from the compositor;
/// clients bind the protocol they speak. Seat-level state is shared via
/// [`super::InputMethodHandle`].
#[derive(Debug)]
pub struct InputMethodManagerState {
    _zwp: V2Manager,
    _xx: V3Manager,
    _keyboard_filter: Option<KeyboardFilterManagerState>,
}

impl InputMethodManagerState {
    /// Create input-method manager globals with a shared client filter.
    ///
    /// Does not advertise the keyboard-filter global; use
    /// [`Self::new_with_keyboard_filter`] when the compositor needs IME key
    /// interception (typical on desktop).
    pub fn new<D, F>(display: &DisplayHandle, filter: F) -> Self
    where
        D: GlobalDispatch<ZwpInputMethodManagerV2, InputMethodManagerGlobalData>,
        D: Dispatch<ZwpInputMethodManagerV2, GlobalData>,
        D: Dispatch<ZwpInputMethodV2, V2UserData<D>>,
        D: GlobalDispatch<XxInputMethodManagerV2, InputMethodManagerGlobalData>,
        D: Dispatch<XxInputMethodManagerV2, GlobalData>,
        D: Dispatch<XxInputMethodV1, V3UserData<D>>,
        D: Dispatch<XxInputPopupSurfaceV2, InputMethodPopupSurfaceUserData>,
        D: Dispatch<XxInputPopupPositionerV1, PositionerUserData>,
        D: SeatHandler,
        D: 'static,
        F: for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static,
    {
        let filter: Arc<dyn for<'c> Fn(&'c Client) -> bool + Send + Sync> = Arc::new(filter);
        Self {
            _zwp: V2Manager::new::<D>(display, filter.clone()),
            _xx: V3Manager::new::<D>(display, filter),
            _keyboard_filter: None,
        }
    }

    /// Create input-method manager globals and the keyboard-filter global.
    ///
    /// Both use the same client filter. Prefer this for desktop compositors
    /// where IMEs bind `xx_keyboard_filter` to intercept keys.
    pub fn new_with_keyboard_filter<D, F>(display: &DisplayHandle, filter: F) -> Self
    where
        D: GlobalDispatch<ZwpInputMethodManagerV2, InputMethodManagerGlobalData>,
        D: Dispatch<ZwpInputMethodManagerV2, GlobalData>,
        D: Dispatch<ZwpInputMethodV2, V2UserData<D>>,
        D: GlobalDispatch<XxInputMethodManagerV2, InputMethodManagerGlobalData>,
        D: Dispatch<XxInputMethodManagerV2, GlobalData>,
        D: Dispatch<XxInputMethodV1, V3UserData<D>>,
        D: Dispatch<XxInputPopupSurfaceV2, InputMethodPopupSurfaceUserData>,
        D: Dispatch<XxInputPopupPositionerV1, PositionerUserData>,
        D: GlobalDispatch<XxKeyboardFilterManagerV1, KeyboardFilterManagerGlobalData>,
        D: Dispatch<XxKeyboardFilterManagerV1, KeyboardFilterManagerUserData>,
        D: SeatHandler,
        D: 'static,
        F: for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static,
    {
        let filter: Arc<dyn for<'c> Fn(&'c Client) -> bool + Send + Sync> = Arc::new(filter);
        let keyboard_filter = {
            let filter = filter.clone();
            KeyboardFilterManagerState::new::<D, _>(display, move |client| filter(client))
        };
        Self {
            _zwp: V2Manager::new::<D>(display, filter.clone()),
            _xx: V3Manager::new::<D>(display, filter),
            _keyboard_filter: Some(keyboard_filter),
        }
    }
}
