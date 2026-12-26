//! Adapters of the 64-bit build for the routines whose callers and copy disagree about `this`.
//!
//! A thiscall routine of the original that never reads ecx was ported without `this` (stdcall), while its callers pass
//! it as the original does; or the opposite. In 32 bits `this` travels in ecx, apart from the others, and both work. In
//! 64 bits it is the first of the list and moves the rest. The code at the routine's address puts them in place.
//! The table is written by engenharia-reversa/conferir_abi64.py --write, which checks every call.

/// (address, the callers' `this` is dropped (true) or a null one is added (false), the copy's number of arguments)
const ADAPTERS: &[(u32, bool, u8)] = &[
    (0x41a630, false, 3), // awol_post_missed_training_news
    (0x42b130, true, 0), // bra_nat_first_exchange_state_league_clubs
    (0x42b520, true, 0), // bra_nat_first_refresh_third_division_clubs
    (0x4a2810, true, 3), // comp_stats_get_team_stat_label
    (0x4a2b10, true, 3), // comp_stats_get_player_stat_label
    (0x4a2ec0, true, 2), // comp_stats_get_team_entry_value
    (0x4a5010, true, 3), // comp_stats_get_record_period_label
    (0x4cb0a0, true, 3), // contract_manager_raise_match_morale
    (0x4cc3a0, true, 4), // contract_manager_write_morale_comparison_text
    (0x4ce450, true, 2), // contract_manager_lowest_wage_demand
    (0x5621f0, true, 2), // display_press_scrollbar_key
    (0x5c52d0, true, 1), // friendly_club_reputation_tier
    (0x5c74d0, true, 1), // friendly_get_rest_days_for_kind
    (0x630c50, true, 3), // injury_get_category_name
    (0x631dc0, true, 2), // injury_write_match_injury_text
    (0x69b780, true, 1), // open_resign_confirm_dialog
    (0x69fef0, true, 3), // news_job_rumour_text
    (0x6a1190, true, 3), // news_manager_under_pressure_text
    (0x6a1d60, true, 3), // news_manager_departure_text
    (0x6a3060, true, 3), // news_manager_appointment_text
    (0x6a4550, true, 3), // news_fa_expectations_text
    (0x6a8770, true, 3), // get_board_request_option_text
    (0x6a9e20, true, 3), // get_fa_request_option_text
    (0x6ac880, true, 3), // news_board_ultimatum_text
    (0x6adb70, true, 3), // news_ultimatum_response_text
    (0x6ae180, true, 2), // is_board_request_available
    (0x6d5cd0, true, 1), // code_byte
    (0x6d8d10, true, 4), // event_text
    (0x729bd0, true, 2), // match_stats_get_record_bucket
    (0x72bbf0, true, 3), // media_queue_player_apology_news
    (0x735160, true, 4), // media_format_response_option_label
    (0x76d9b0, true, 2), // national_teams_player_is_eligible
    (0x76da80, true, 3), // national_teams_player_in_squad
    (0x76e070, true, 1), // class_by_national_side
    (0x76fd10, true, 3), // national_teams_post_player_called_up_news
    (0x775790, true, 1), // national_or_special
    (0x776380, true, 1), // dislikes_national_side
    (0x79c5c0, false, 3), // officials_manager_add_random_officials
    (0x7a7150, true, 1), // player_regen_score_non_player_candidate
    (0x7a8eb0, true, 3), // player_regen_write_youth_promotion_news_text
    (0x7a9650, true, 3), // player_regen_write_retirement_news_text
    (0x7aa4c0, true, 3), // player_regen_write_retirement_announcement_text
    (0x83bd00, true, 1), // position_code
    (0x844280, true, 1), // shortlist_manager_remove_from_transfer_list
    (0x8442b0, true, 1), // shortlist_manager_add_to_loan_list
    (0x8442d0, true, 1), // shortlist_manager_remove_from_loan_list
    (0x84b180, true, 3), // passes_work_permit_check
    (0x84b230, true, 3), // shortlist_manager_max_fee_for_squad_status
    (0x84c7f0, true, 0), // printer_is_installed
    (0x862720, true, 6), // staff_contract_calc_unset_default_wage
    (0x864550, true, 6), // staff_contract_default_staff_contract
    (0x8c54c0, true, 1), // transfer_manager_get_squad_status_reason
    (0x8c5560, true, 2), // transfer_manager_is_rejection_reason_valid
    (0x8c6db0, true, 1), // transfer_manager_close_offer_contract_offers
    (0x8d0780, true, 3), // transfer_manager_calc_compensation_fee
    (0x8d0a70, true, 1), // player_club_uses_bosman
];

/// What to jump to at `address` for the copy at `target`.
pub(crate) unsafe fn adapt(address: u32, target: u32) -> u32 {
    let Some(&(_, drop, n)) = ADAPTERS.iter().find(|a| a.0 == address) else { return target };
    let n = n as u32;
    let mut c: Vec<u8> = Vec::new();
    let frame = 0x28 + 16 * (n.saturating_sub(4)).div_ceil(2); // the home space, the arguments past the fourth, aligned
    c.extend([0x48, 0x81, 0xec]); // sub rsp, frame
    c.extend(frame.to_le_bytes());
    let from = |k: u32| (frame + 8 + 8 * k).to_le_bytes(); // the caller's slot k
    // the arguments past the fourth first: they go through rax and touch no argument register
    for k in 4..n {
        c.extend([0x48, 0x8b, 0x84, 0x24]); // mov rax, [rsp + from]
        c.extend(from(if drop { k + 1 } else { k - 1 }));
        if !drop && k == 4 {
            c.truncate(c.len() - 8);
            c.extend([0x4c, 0x89, 0xc8]); // mov rax, r9: the caller's fourth is the copy's fifth
        }
        c.extend([0x48, 0x89, 0x84, 0x24]); // mov [rsp + 8k], rax
        c.extend((8 * k).to_le_bytes());
    }
    if drop {
        c.extend([0x48, 0x89, 0xd1, 0x4c, 0x89, 0xc2, 0x4d, 0x89, 0xc8]); // mov rcx, rdx; mov rdx, r8; mov r8, r9
        if n >= 4 {
            c.extend([0x4c, 0x8b, 0x8c, 0x24]); // mov r9, [rsp + from]
            c.extend(from(4));
        }
    } else {
        c.extend([0x4d, 0x89, 0xc1, 0x49, 0x89, 0xd0, 0x48, 0x89, 0xca, 0x31, 0xc9]); // mov r9, r8; mov r8, rdx; mov rdx, rcx; xor ecx, ecx
    }
    c.push(0xb8); // mov eax, target; call rax
    c.extend(target.to_le_bytes());
    c.extend([0xff, 0xd0, 0x48, 0x81, 0xc4]); // add rsp, frame; ret
    c.extend(frame.to_le_bytes());
    c.push(0xc3);
    let p = crate::detours::executable(c.len() as u32);
    core::ptr::copy_nonoverlapping(c.as_ptr(), p as *mut u8, c.len());
    p
}
