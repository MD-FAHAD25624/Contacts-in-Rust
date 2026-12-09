// Contacts App

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::Path;

// the file where contacts are saved between sessions
const SAVE_FILE: &str = "contacts.txt";
const DELIM: char = '|';

// -------------------------------------------------------
// INPUT HELPERS — the ONLY places that touch stdin
// -------------------------------------------------------

// Prints the prompt and returns the trimmed line (may be empty).
// Exits cleanly on EOF (Ctrl-D / closed input) instead of looping forever.
fn read_line(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) | Err(_) => {
            println!("\nInput closed. Goodbye!");
            std::process::exit(0);
        }
        Ok(_) => input.trim().to_string(),
    }
}

// Like read_line, but keeps asking until the line is valid and non-empty.
fn read_nonempty(prompt: &str) -> String {
    loop {
        let input = read_line(prompt);
        if input.is_empty() {
            println!("Input cannot be empty. Please try again.");
        } else if input.contains(DELIM) {
            println!("The character '|' is not allowed. Please try again.");
        } else {
            return input;
        }
    }
}

// Validates a phone number: must contain at least 3 digits and only
// digits, spaces, '-', '(', ')', or a leading '+'.
fn is_valid_phone_number(s: &str) -> bool {
    let digit_count = s.chars().filter(|c| c.is_ascii_digit()).count();
    if digit_count < 3 {
        return false;
    }

    s.chars().enumerate().all(|(i, c)| {
        c.is_ascii_digit()
            || matches!(c, ' ' | '-' | '(' | ')')
            || (c == '+' && i == 0)
    })
}

// Asks for a phone number until it is non-empty, delimiter-free, and valid.
fn read_phone_number(prompt: &str) -> String {
    loop {
        let input = read_nonempty(prompt);
        if is_valid_phone_number(&input) {
            return input;
        }
        println!(
            "Please enter a valid phone number (digits, spaces, '-', '(', ')', or leading '+')."
        );
    }
}

// Menu choice: asks until the user enters a number from 1 to max.
fn read_option(prompt: &str, max: usize) -> usize {
    loop {
        match read_line(prompt).parse::<usize>() {
            Ok(n) if (1..=max).contains(&n) => return n,
            _ => println!("Please enter a number between 1 and {}.", max),
        }
    }
}

// Asks until the user answers yes/y or no/n.
fn read_yes_no(prompt: &str) -> bool {
    loop {
        match read_line(&format!("{} (yes/no):", prompt))
            .to_lowercase()
            .as_str()
        {
            "yes" | "y" => return true,
            "no" | "n" => return false,
            _ => println!("Please type yes or no."),
        }
    }
}

// -------------------------------------------------------
// HELPERS
// -------------------------------------------------------

// Asks for a name (never empty).
fn read_name(prompt: &str) -> String {
    read_nonempty(prompt)
}

// -------------------------------------------------------
// FILE HELPERS
// Each line holds one contact: name|number
// -------------------------------------------------------
fn save_contacts(contacts: &HashMap<String, String>) {
    // A HashMap has no fixed order, so sort the names to keep the file tidy
    let mut names: Vec<&String> = contacts.keys().collect();
    names.sort();

    let mut lines: Vec<String> = Vec::new();
    for name in names {
        lines.push(format!("{}{}{}", name, DELIM, contacts[name]));
    }

    let mut content = lines.join("\n");
    if !content.is_empty() {
        content.push('\n');
    }

    if let Err(e) = fs::write(SAVE_FILE, content) {
        println!("Warning: Could not save contacts: {}", e);
    }
}

// Returns an empty HashMap if the file does not exist yet.
fn load_contacts() -> HashMap<String, String> {
    let mut contacts: HashMap<String, String> = HashMap::new();

    if !Path::new(SAVE_FILE).exists() {
        return contacts;
    }

    let content = match fs::read_to_string(SAVE_FILE) {
        Ok(c) => c,
        Err(e) => {
            println!("Warning: Could not load contacts: {}", e);
            return contacts;
        }
    };

    for line in content.lines().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        match line.split_once(DELIM) {
            Some((name, number)) => {
                contacts.insert(name.to_string(), number.to_string());
            }
            None => println!("Warning: skipping malformed line: {}", line),
        }
    }

    contacts
}

// -------------------------------------------------------
// FEATURES
// -------------------------------------------------------

// Shows all contacts, sorted and numbered.
fn show_all_contacts(contacts: &HashMap<String, String>) {
    if contacts.is_empty() {
        println!("No contacts saved yet.");
        return;
    }

    println!("\n--- All Contacts ---");
    let mut sorted: Vec<_> = contacts.iter().collect();
    sorted.sort();

    for (i, (name, number)) in sorted.iter().enumerate() {
        println!("{}. {} --> {}", i + 1, name, number);
    }
}

fn add_contact(contacts: &mut HashMap<String, String>) {
    show_all_contacts(contacts);

    let name = read_name("Enter the contact's name:");
    let needle = name.to_lowercase();

    let key = if let Some(existing) = contacts.keys().find(|k| k.to_lowercase() == needle) {
        let existing = existing.clone();
        if !read_yes_no(&format!(
            "Warning: '{}' already exists (saved as '{}'). Overwrite?",
            name, existing
        )) {
            println!("Addition cancelled.");
            return;
        }
        existing
    } else {
        name.clone()
    };

    let number = read_phone_number("Enter the phone number:");
    contacts.insert(key, number);
    save_contacts(contacts);

    println!("Contact '{}' saved successfully!", name);
}

fn search_contact(contacts: &HashMap<String, String>) {
    let search = read_nonempty("Enter the name to search:");
    let needle = search.to_lowercase();

    match contacts.iter().find(|(k, _)| k.to_lowercase() == needle) {
        Some((_, number)) => println!("Phone number: {}", number),
        None => println!("No contact found for '{}'.", search),
    }
}

fn delete_contact(contacts: &mut HashMap<String, String>) {
    show_all_contacts(contacts);
    if contacts.is_empty() {
        return;
    }
    let name = read_nonempty("Enter the name of the contact to delete:");
    let needle = name.to_lowercase();

    let key = match contacts.keys().find(|k| k.to_lowercase() == needle) {
        Some(k) => k.clone(),
        None => {
            println!("No contact found for '{}'.", name);
            return;
        }
    };

    if read_yes_no(&format!("Are you sure you want to delete '{}'?", key)) {
        contacts.remove(&key);
        save_contacts(contacts);
        println!("Contact '{}' deleted.", key);
    } else {
        println!("Deletion cancelled.");
    }
}

// -------------------------------------------------------
// MAIN
// -------------------------------------------------------
fn main() {
    let mut contacts = load_contacts();

    loop {
        println!("\n===== CONTACTS APP =====");
        println!("1. Add a contact");
        println!("2. Look up a contact");
        println!("3. Show all contacts");
        println!("4. Delete a contact");
        println!("5. Exit");
        println!("{}", "=".repeat(24));
        match read_option("Enter your choice:", 5) {
            1 => add_contact(&mut contacts),
            2 => search_contact(&contacts),
            3 => show_all_contacts(&contacts),
            4 => delete_contact(&mut contacts),
            _ => {
                println!("Goodbye!");
                break;
            }
        }
    }
}
