use crate::card::Card;

mod utils;
mod card;
mod battle;
mod items;
mod loader;

fn main() {
    let mut all_enemy: Vec<Card> = crate::loader::load_enemy();
    let mut card: Card = Card::new();

    battle::round_fight(&mut card, &mut all_enemy[3]);

}
