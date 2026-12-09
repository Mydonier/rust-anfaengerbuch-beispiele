use std::io;    

fn main() {
    let mut input = String::new(); 
    let mut wahl = String::new();
    loop {
        println!("Wie soll umgerechnet werden?");
        println!("1 für Celsius zu Fahrenheit");
        println!("2 für Fahrenheit zu Celsius");
        println!("oder 'x' zum Beenden");
        wahl = eingabe_lesen();
        match   {  
            wahl = "1" => {
                println!("Bitte gib eine Temperatur in Celsius ein (oder 'x' zum Beenden):");
                let celsius = eingabe_lesen();
                println!("\n{:.2} °C sind {:.2} °F", celsius, celsius_zu_fahrenheit(celsius));
            },
            wahl = "2" => {
                println!("Bitte gib eine Temperatur in Fahrenheit ein (oder 'x' zum Beenden):");
                let fahrenheit = eingabe_lesen();
                println!("\n{:.2} °F sind {:.2} °C", fahrenheit, fahrenheit_zu_celsius(fahrenheit));
            },
            wahl = "x" => {
                println!("Programm wird beendet.");
                break;
                
            },
            _ => {
                println!("Bitte wähle 1, 2 oder 'x'.");
            }
            
        } // Ende der match-Anweisung
        
    } // Ende der loop Schleife 
                
} // Ende der main-Funktion
  
// Funktion, die für die Eingabe von der Tastatur zuständig ist. 
// Sie liest eine Eingabe von der Tastatur und wandelt sie in eine Zahl um. 
// Wenn die Eingabe keine gültige Zahl ist, wird eine 
// Fehlermeldung ausgegeben und die Funktion wird erneut aufgerufen, 
// bis eine gültige Zahl eingegeben wurde. 
fn eingabe_lesen() -> f64 { 
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Fehler beim Lesen der Eingabe");
    let input = input.trim();
    match input.parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Bitte gib eine gültige Zahl ein.");
            // Rekursiver Aufruf, bis eine gültige Zahl eingegeben wird
            return eingabe_lesen(); 
        } // Ende der match-Anweisung
    } // Ende der Funktion eingabe_lesen
} // Ende der Funktion eingabe_lesen
    
fn celsius_zu_fahrenheit(celsius: f64) -> f64 {
   // Hier die Umrechnung von Celsius zu Fahrenheit durchführen
} // Ende der Funktion celsius_zu_fahrenheit

fn fahrenheit_zu_celsius(fahrenheit: f64) -> f64 {
    // Hier die Umrechnung von Fahrenheit zu Celsius durchführen
} // Ende der Funktion fahrenheit_zu_celsius
