#![feature(proc_macro_hygiene)]

use smash::app::lua_bind::*;
use smash::lib::lua_const::*;
use smash::app::*;
use smashline::*;

unsafe fn can_act(boma: *mut BattleObjectModuleAccessor) -> bool {
    let s = StatusModule::status_kind(boma);
    s == *FIGHTER_STATUS_KIND_WAIT
        || s == *FIGHTER_STATUS_KIND_WALK
        || s == *FIGHTER_STATUS_KIND_DASH
        || s == *FIGHTER_STATUS_KIND_RUN
        || s == *FIGHTER_STATUS_KIND_JUMP
        || s == *FIGHTER_STATUS_KIND_FALL
        || s == *FIGHTER_STATUS_KIND_APPEAL
}

unsafe fn go(boma: *mut BattleObjectModuleAccessor, status: i32) {
    StatusModule::change_status_request_from_script(boma, status, true);
}

#[fighter_frame_callback]
fn one_button_specials(fighter: &mut L2CFighterCommon) {
    unsafe {
        let boma = smash::app::sv_system::battle_object_module_accessor(fighter.lua_state_agent);
        if utility::get_category(&mut *boma) != *BATTLE_OBJECT_CATEGORY_FIGHTER {
            return;
        }
        let kind = utility::get_kind(&mut *boma);

        let btn_r  = ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_HI);
        let btn_zl = ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_APPEAL_LW);
        if !(btn_r || btn_zl) || !can_act(boma) {
            return;
        }

        if kind == *FIGHTER_KIND_RYU {
            if btn_r  { go(boma, *FIGHTER_RYU_STATUS_KIND_SPECIAL_N_COMMAND); }
            if btn_zl { go(boma, *FIGHTER_RYU_STATUS_KIND_SPECIAL_N2_COMMAND); }
        } else if kind == *FIGHTER_KIND_KEN {
            if btn_r  { go(boma, *FIGHTER_KEN_STATUS_KIND_SPECIAL_HI_COMMAND); }
            if btn_zl { go(boma, *FIGHTER_KEN_STATUS_KIND_SPECIAL_LW_COMMAND); }
        } else if kind == *FIGHTER_KIND_DOLLY {
            if btn_r  { go(boma, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_LW_COMMAND); }
            if btn_zl { go(boma, *FIGHTER_DOLLY_STATUS_KIND_SPECIAL_HI_COMMAND); }
        } else if kind == *FIGHTER_KIND_DEMON {
            if btn_r  { go(boma, *FIGHTER_DEMON_STATUS_KIND_SPECIAL_S_COMMAND); }
            if btn_zl { go(boma, *FIGHTER_DEMON_STATUS_KIND_SPECIAL_LW_COMMAND); }
        }
    }
}

#[skyline::main(name = "one_button_specials")]
pub fn main() {
    smashline::install_agent_frame_callbacks!(one_button_specials);
}
