#[derive(Debug)]
struct Card {
    suit: String,
    value: String,
    card: String,
}

#[derive(Debug)]
struct Deck {
    cards: Vec<Card>,
}
fn main() {
    let suits = ["Hearts", "Spades", "Diamonds", "Clubs"];
    let values = ["Ace", "Two", "Three"];

    let mut cards = Vec::new();

    for suit in suits {
        for value in values {
            let card_in_deck = Card {
                suit: String::from(suit),
                value: String::from(value),
                card: format!("{} of {}", value, suit),
            };
            cards.push(card_in_deck);
        }
    }
    let deck = Deck { cards };
    println!("Here is your deck: {:#?}", deck);
}
