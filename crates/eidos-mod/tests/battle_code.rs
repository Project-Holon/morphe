//! The battle actions, events and names of eidos 0.3.2 in rules.

use std::fs;

use eidos_mod::modcode::check_rule;

fn errors(body: &str) -> Vec<String> {
    let text = format!("language 1\nrule a on battle.code\n    {body}\n");
    let list = check_rule(&text, None);
    list.into_iter().map(|d| d.message).collect()
}

#[test]
fn rules_of_battle_code() {
    for good in [
        "when event.point == 31 && battle_value[2] == event.owner\n    do battle fail",
        "when event.kind == 7 && event.id == weather.snow\n    do battle weather snow, 5",
        "when battle_terrain == terrain.volcanic\n    do battle terrain volcanic",
        "do battle terrain 3, 8, 0, 0",
        "do battle damage event.owner, max(max_hp[event.mon] / 8, 1)",
        "do battle line 0, battle_text.glow, event.owner",
        "when knows[battler[event.owner], 57] == 1\n    do battle stat ally[event.owner], 1, 2",
        "do battle field_add 6, event.owner, 5 before_move turn_forms",
        "do battle use_move event.owner, last_move[event.owner], last_target[event.owner]",
    ] {
        assert_eq!(errors(good), Vec::<String>::new(), "{good}");
    }
    for bad in [
        "do battle dance event.owner",
        "do battle switch_out",
        "do battle field_add 6, event.owner, 5 no_such_event",
        "when terrain == 3\n    do battle fail",
    ] {
        assert!(!errors(bad).is_empty(), "{bad}");
    }
    let quiet = "language 1\nrule a on mon.cure\n    do refuse quiet\n";
    assert!(check_rule(quiet, None).is_empty());
}

/// Every rule of a folder, for a whole mod: `EIDOS_RULES=<folder>`.
#[test]
fn rules_of_a_folder() {
    let Some(dir) = std::env::var_os("EIDOS_RULES") else {
        return;
    };
    for file in fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        for d in check_rule(&fs::read_to_string(&path).unwrap(), None) {
            println!("{}: {}", path.display(), d.message);
        }
    }
}
