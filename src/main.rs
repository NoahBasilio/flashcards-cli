use std::{io::{self, Write}, path::PathBuf};
use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Flashcard {
    question: String,
    answer: String,
}

impl Flashcard {
    fn new(question: String, answer: String) -> Flashcard {
        Flashcard {question, answer}
    }
}

fn main() {
    let deck_path = dirs::data_dir().expect("failed to find data directory").join("flashcards").join("deck.json");
    clear_terminal();
    let mut cards = load_cards(&deck_path);
    loop {
        println!("\n========================");
        println!("| {} |", "Terminal Flashcards!".green().bold());
        println!("========================");
        println!("| 1. Add Card          |");
        println!("| 2. List Cards        |");
        println!("| 3. Quiz              |");
        println!("| 4. {}              |", "Quit".red());
        println!("========================");

        let user_input = prompt();
    
        match user_input.as_str() {
            "1" => {
                add_card(&mut cards);
                save_cards(&cards, &deck_path);
            }
            "2" => {
                if !list_cards(&cards) {
                    println!("\nThis deck of flashcards is {}.\nPlease add some flashcards before listing them.", "empty".red().bold());
                }
            },
            "3" => {
                if let None = quiz_cards(&cards) {
                    println!("\nThis deck of flashcards is {}.\nPlease add some flashcards before quizzing yourself.", "empty".red().bold());
                }
            },
            "4" => {
                clear_terminal();
                println!("\n{}", "Thank you for using Flashcard CLI!".green().bold().underline());
                save_cards(&cards, &deck_path);
                break;
            },
            _ => {
                clear_terminal();
                println!("\n\nThat is not a valid option.");
            },
        }
    }
}

// literally just clears the terminal
fn clear_terminal() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().expect("failed to flush stdout");
}

// adds a card to the deck of cards that is used throughout the whole program.
fn add_card(card_deck: &mut Vec<Flashcard>) {
    clear_terminal();
    println!("\n\nWhat is the question?");
    let card_question = prompt();

    println!("\nWhat is the answer?");
    let card_answer = prompt();

    clear_terminal();
    if card_answer.is_empty() && card_question.is_empty() {
        println!("\nYou cannot create an empty flashcard.");
    } else if card_question.is_empty() {
        println!("\nPlease provide a question.");
    } else if card_answer.is_empty() {
        println!("\nPlease provide an answer.");
    } else {
        card_deck.push(Flashcard::new(
            card_question.to_string(), 
            card_answer.to_string(),
        ));
    }
}

// lists every card in the main flashcard deck
fn list_cards(card_deck: &[Flashcard]) -> bool {
    clear_terminal();
    
    if card_deck.is_empty() {
        return false;
    }

    for (index, card) in card_deck.iter().enumerate() {
        println!("\n\n===============");
        println!("Flashcard #{} of {}\n", index + 1, card_deck.len());
        println!("Q: {}", card.question);
        println!("A: {}", card.answer);
        println!("===============");
        println!("{}", "-- Enter: next --".dimmed().bold());
        let _ = io::stdin().read_line(&mut String::new());
        clear_terminal();
    }

    return true;
}

fn quiz_cards(card_deck: &[Flashcard]) -> Option<usize> {
    clear_terminal();
    if card_deck.is_empty() {
        return None;
    } 
    
    let mut score = 0;
    for (index, card) in card_deck.iter().enumerate() {
        println!("\n\n===============");
        println!("Question #{} of {}", index + 1, card_deck.len());
        println!("Question: {}", card.question);
        println!("===============\n");

        println!("What is the answer to this flashcard?");

        let quiz_answer = prompt();
        
        if quiz_answer.eq_ignore_ascii_case(&card.answer) {
            score += 1;
            println!("\n{}", "Correct!".green().bold());
        } else {
            println!("\n{} The answer is: {}", "Incorrect.".red().bold(), card.answer.green());
        }
        if index + 1 == card_deck.len() {
            println!("You got {} out of {} questions right!", score, card_deck.len());
        }
        println!("{}", "-- Enter: next --".dimmed().bold());
        let _ = io::stdin().read_line(&mut String::new());
        clear_terminal();
        
    }
    return Some(score);
}

fn prompt() -> String {
    print!("{} ", ">".dimmed().bold());
    io::stdout().flush().expect("failed to flush stdout");

    let mut s = String::new();

    io::stdin()
        .read_line(&mut s)
        .expect("failed to read line");

    return s.trim().to_string();
}

fn save_cards(card_deck: &[Flashcard], deck_path: &PathBuf) {
    let deck_data = serde_json::to_string_pretty(card_deck).expect("Failed to serialize flashcards.");
    std::fs::create_dir_all(deck_path.parent().unwrap()).expect("failed to create directory.");
    std::fs::write(deck_path, deck_data).expect("Failed to read deck data.");
}

fn load_cards(deck_path: &PathBuf) -> Vec<Flashcard> {
    let deck_data = std::fs::read_to_string(deck_path);
    match deck_data {
        Ok(contents) => {
            serde_json::from_str(&contents).expect("failed to parse deck.json")
        }
        Err(_) => Vec::new(),
    }   
}