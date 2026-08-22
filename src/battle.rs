use crate::battle::SpecialMovements::{CriticalAttack, DeusExMachina, HealByDamage, Invulnerability};
use crate::card::Card;
use crate::utils::read_input;
use crate::items::Item;

use rand::Rng;

pub enum SpecialMovements {
    HealByDamage,
    CriticalAttack,
    Invulnerability,
    DeusExMachina
}

pub enum BattleState {
    Waiting,
    Attack,
    UseItem,
    Scape,
    Special(SpecialMovements)
    
} 

pub fn round_fight(player: &mut Card, enemy: &mut Card) {
    loop {
        println!("----TURNO----");
        println!("{}: {} HP", player.name, player.hp);
        println!("{}: {} HP", enemy.name, enemy.hp);

        let choice: String = read_input("Choice: [1] Attack [2] UseItem [3] Scape [4] Special <<<< ");

        let action: BattleState = match choice.as_str() {
            "1" => BattleState::Attack,
            "2" => BattleState::UseItem,
            "3" => BattleState::Scape,
            "4" => {
                    println!("Total of charged Special: {}", player.special_points);
                    choice_special()
                }
            _ => {
                println!("Invalid! You lost your turn.");
                BattleState::Waiting
            }
        };

        // Player turn
        let situation: bool = player_turn(player, enemy, &action);
        if situation {
            println!("You scaped.");
            break;
        }

        if enemy.is_alive() == false{
            println!("You Win! {} defeated", enemy.name);
            break;
        }

        // Enemy turn
        enemy_turn(player, enemy);

        if player.is_alive() == false{
            println!("Game Over");
            break;
        }

        if player.is_alive() && enemy.is_alive() {
            player.special_points += 1;
        }

    }
}

fn player_turn(player: &mut Card, enemy: &mut Card, action: &BattleState) -> bool{
    match action {
        BattleState::Attack => {
            let p_damage: i32 = calculate_damage(player.attack, enemy.defense); // Damage attack of player
            println!("You caused {} of damage.", p_damage);
            enemy.take_damage(p_damage);
        }   

        BattleState::UseItem => {
            if search_inventory(player){
                let choice = read_input("Select a item (or 0 to cancel): ");
                
                if let Ok(num) = choice.parse::<usize>() {
                    if num == 0 {
                        println!("Canceling...");
                    } else if num > 0 && num <= player.inventory.len() {
                        let item_selected = player.inventory.remove(num - 1);
                        item_selected.apply(player);

                    } else {
                        println!("Invalid item number!");
                    }
                } else {
                    println!("Type a valid number.");
                    
                }
            }
        }

        BattleState::Scape => {
            if try_flee(player, enemy) {
                return true;
            } else {
                println!("O inimigo impediu sua fuga!");
            }
        }

        BattleState::Special(action) => {
            if player.special_points == 0 {
                println!("No special energy.");
                return false;
            }

            let multiplier: i32 = player.special_points;
            println!("You increased {}x", multiplier);

            match action {
                SpecialMovements::CriticalAttack => {
                    let base_damage = calculate_damage(player.attack, enemy.defense);
                    let critital_damage = base_damage * multiplier;

                    println!("Critical attack!");
                    println!("You caused {} of damage.", critital_damage);
                    enemy.take_damage(critital_damage);
                }

                SpecialMovements::HealByDamage => {
                    let base_damage = calculate_damage(player.attack, enemy.defense);
                    enemy.take_damage(base_damage);

                    let heal = base_damage * (multiplier / 2);
                    player.hp = (player.hp + heal).min(player.hp_max);
                    println!("Dark Drain! Dealt {} damage and healed {} HP!", base_damage, heal);
                }

                SpecialMovements::DeusExMachina => {
                    if multiplier < 10 {
                        println!("The deity ignored you. Needed {} special points", player.special_points);
                        return false;
                    }

                    let mut rng = rand::thread_rng();
                    let lucky = rng.gen_range(0..100);

                    match lucky {
                        0..20 => {
                            println!("DEUS EX MACHINA! The enemy has been obliterated from existence.");
                            enemy.hp = 0;
                        }

                        20..40 => {
                            println!("Blessed card. Life has been restored.");
                            player.hp = player.hp_max;
                        }

                        _ => {
                            println!("Nothing ever happens...");
                        }
                    }
                }

                SpecialMovements::Invulnerability => {
                    player.is_invulnerable = multiplier;
                }
            }

            player.special_points = 0; 
        }
        _ => (),
    }

    false
}

fn choice_special() -> BattleState{
    let choice: String = read_input("Choice: [0] None [1] HealByDamage [2] CriticalAttack [3] Invulnerability
                                                    [4] DeusExMachina <<<< ");
    let action: BattleState = match choice.as_str() {
        "0" => BattleState::Attack,
        "1" => BattleState::Special(HealByDamage),
        "2" => BattleState::Special(CriticalAttack),
        "3" => BattleState::Special(Invulnerability),
        "4" => BattleState::Special(DeusExMachina),
        _ => {
            println!("Invalid! You lost your turn.");
            BattleState::Waiting
        }
    };

    action
}

fn enemy_turn(player: &mut Card, enemy: &mut Card) {
    // inteligence based on level
    match enemy.level {
        1 => {
            let e_damage: i32 = calculate_damage(enemy.attack, player.defense);
            player.take_damage(e_damage);
        }
        _ => {

        }
    }
}

fn calculate_damage(attack: i32, defense: i32) -> i32 {
    let power_attack = attack * attack;
    let resistence = attack + defense;
    (power_attack / resistence).max(1)
}

fn try_flee(player: &Card, enemy: &Card) -> bool{
    let player_speed: f32 = player.speed.max(1) as f32;
    let enemy_speed: f32 = enemy.speed.max(1) as f32;

    let sucess_chance: f32 = player_speed / (player_speed + enemy_speed); // talvez adicionar 1.1 para boost
    let sucess_chance: f32 = sucess_chance.clamp(0.05, 0.95);

    let mut rng = rand::thread_rng();
    rng.r#gen::<f32>() < sucess_chance
}

fn search_inventory(player: &Card) -> bool {
    if player.inventory.is_empty() {
        println!("Inventory is empty!");
        false
    }else {
        println!("----INVENTORY----");

        for (index, item) in player.inventory.iter().enumerate() {
            println!("[{}] {:?}", index+1, item);
        }

        true
    }
}