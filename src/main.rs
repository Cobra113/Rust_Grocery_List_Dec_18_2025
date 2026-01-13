// ---------------------------
// External crate imports
// --------------------------
use mysql::*;
use mysql::prelude::*;    // This brings Queryable, exec_drop, query_map, etc.
use mysql::params;         // This brings in the params! macro



use std::io::{self, Write};  //wmp 12/15/2025 used for  enums practice

// ---------------------------
// Command enum (CLI actions)
// ---------------------------

// Represents all commands the user can type in the CLI
// enum Command {
//     Add,
//     List,
//     Remove,
//     Quit,
//     Unknown,
// }

enum Command { //1/6/2026  Addition changes to enum to ask for input and store data in the enum
    Add { name: String, quantity: i32 },
    Remove { id: i32 },
    List,
    Quit,
    Unknown,
}




// ---------------------------
// Data model
// ---------------------------

// Represents a row in the grocery_items SQL table
struct GroceryItem {
    id: i32,
    name: String,
    quantity: i32,
}


// ---------------------------
// Repository trait
// ---------------------------

// Generic repository trait defining common database operations
// T allows this trait to be reused for other models later
trait Repository<T> {
    fn insert(&self, item: &T) -> Result<(), String>;
    fn get_all(&self) -> Result<Vec<T>, String>;
    fn delete_by_id(&self, id: i32) -> Result<(), String>;
}

// ---------------------------
// MySQL repository implementation
// ---------------------------

// Concrete repository using MySQL as the backend
struct MySqlRepository {
    pool: mysql::Pool,
}


// Implement the Repository trait for GroceryItem
impl MySqlRepository {
    fn new(url: &str) -> Result<Self, mysql::Error> {
        Ok(Self {
            pool: mysql::Pool::new(url)?,
        })
    }
}


impl Repository<GroceryItem> for MySqlRepository {
    fn insert(&self, item: &GroceryItem) -> Result<(), String> {
        let mut conn = self.pool.get_conn().map_err(|e| e.to_string())?;

        conn.exec_drop(
            "INSERT INTO grocery_items (name, quantity) VALUES (:name, :quantity)",
            params! {
                "name" => &item.name,
                "quantity" => item.quantity,
            },
        ).map_err(|e| e.to_string())?;

        Ok(())
    }

    fn get_all(&self) -> Result<Vec<GroceryItem>, String> {
        let mut conn = self.pool.get_conn().map_err(|e| e.to_string())?;

        let items = conn
            .query_map(
                "SELECT id, name, quantity FROM grocery_items",
                |(id, name, quantity)| GroceryItem {
                    id,
                    name,
                    quantity,
                },
            )
            .map_err(|e| e.to_string())?;

        Ok(items)
    }

        fn delete_by_id(&self, id: i32) -> Result<(), String> {
        let mut conn = self.pool.get_conn().map_err(|e| e.to_string())?;

        conn.exec_drop(
            "DELETE FROM grocery_items WHERE id = :id",
            params! {
                "id" => id,
            },
        ).map_err(|e| e.to_string())?;

        Ok(())
    }
}


// ---------------------------
// Command parsing
// ---------------------------

// Converts raw user input into a Command enum
// fn parse_command(input: &str) -> Command {
//     match input.trim().to_lowercase().as_str() {
//         "add" => Command::Add,
//         "list" => Command::List,
//         "remove" | "delete" => Command::Remove,
//         "quit" | "exit" => Command::Quit,
//         _ => Command::Unknown,
//     }
// }
fn parse_command(input: &str) -> Command {
    let parts: Vec<&str> = input.trim().split_whitespace().collect();

    match parts.as_slice() {
        // add <name> <quantity>
        ["add", name, qty] => {
            if let Ok(quantity) = qty.parse::<i32>() {
                Command::Add {
                    name: name.to_string(),
                    quantity,
                }
            } else {
                Command::Unknown
            }
        }

        // remove <id> OR delete <id>
        ["remove", id] | ["delete", id] => {
            if let Ok(id) = id.parse::<i32>() {
                Command::Remove { id }
            } else {
                Command::Unknown
            }
        }

        ["list"] => Command::List,
        ["quit"] | ["exit"] => Command::Quit,

        _ => Command::Unknown,
    }
}



fn main() {
    let repo = MySqlRepository::new("mysql://root:git1@localhost/grocery_db")
        .expect("DB connection failed");


    loop {
        print!("Enter command (add, list, remove, quit): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match parse_command(&input) {
            Command::Add { name, quantity } => {
                let item = GroceryItem {
                    id: 0, // MySQL auto-increment
                    name,
                    quantity,
                };

                repo.insert(&item).expect("Insert failed");
                println!("Item added!");
            }

            Command::Remove { id } => {
                repo.delete_by_id(id).expect("Delete failed");
                println!("Item removed.");
            }

            Command::List => {
                let items = repo.get_all().expect("Query failed");
                for item in items {
                    println!("{}: {} (qty {})", item.id, item.name, item.quantity);
                }
            }

            Command::Quit => {
                println!("Goodbye!");
                break;
            }

            Command::Unknown => {
                println!("Unknown command.");
                println!("Usage:");
                println!("  add <name> <quantity>");
                println!("  remove <id>");
                println!("  list");
                println!("  quit");
            }
        }

        
    }
}


// fn main() {
//     let repo = MySqlRepository::new("mysql://root:git1@localhost/grocery_db")
//         .expect("DB connection failed");


//     loop {
//         print!("Enter command (add, list, remove, quit): ");
//         io::stdout().flush().unwrap();

//         let mut input = String::new();
//         io::stdin().read_line(&mut input).unwrap();

//         match parse_command(&input) {
//         Command::Add => {
//             // Ask for item name
//             print!("Enter item name: ");
//             io::stdout().flush().unwrap();

//             let mut name = String::new();
//             io::stdin().read_line(&mut name).unwrap();
//             let name = name.trim().to_string();

//             // Ask for quantity
//             print!("Enter quantity: ");
//             io::stdout().flush().unwrap();

//             let mut quantity_input = String::new();
//             io::stdin().read_line(&mut quantity_input).unwrap();

//             let quantity: i32 = match quantity_input.trim().parse() {
//                 Ok(q) => q,
//                 Err(_) => {
//                     println!("Invalid quantity.");
//                     return;
//                 }
//             };

//             let item = GroceryItem {
//                 id: 0, // MySQL auto-increments
//                 name,
//                 quantity,
//             };

//             repo.insert(&item).expect("Insert failed");
//             println!("Item added!");
// }
//             Command::List => {
//                 let items = repo.get_all().expect("Query failed");
//                 for item in items {
//                     println!("{} (qty {})", item.name, item.quantity);
//                 }
//             }

//             Command::Quit => {
//                 println!("Goodbye!");
//                 break;
//             }

//             Command::Unknown => {
//                 println!("Unknown command.");
//             }



//             Command::Remove => {
//                 // Show items first (very important UX)
//                 let items = repo.get_all().expect("Query failed");

//                 if items.is_empty() {
//                     println!("No items to remove.");
//                     return;
//                 }

//                 println!("Current items:");
//                 for item in &items {
//                     println!("{}: {} (qty {})", item.id, item.name, item.quantity);
//                 }

//                 // Ask for ID
//                 print!("Enter the ID of the item to remove: ");
//                 io::stdout().flush().unwrap();

//                 let mut id_input = String::new();
//                 io::stdin().read_line(&mut id_input).unwrap();

//                 let id: i32 = match id_input.trim().parse() {
//                     Ok(id) => id,
//                     Err(_) => {
//                         println!("Invalid ID.");
//                         return;
//                     }
//                 };

//                 repo.delete_by_id(id).expect("Delete failed");
//                 println!("Item removed.");
//             }
//         }
//     }
// }



// fn main() {
//     let url = "mysql://root:git1@localhost:3306/grocery_db";




//     let repo = MySqlRepository {
//         pool: mysql::Pool::new(url).expect("Failed to connect to MySQL"),
//     };

//     // Create a grocery item
//     let item = GroceryItem {
//         id: 0, // MySQL will auto-increment
//         name: "Bananas".into(),
//         quantity: 6,
//     };

//     // Insert it
//     repo.insert(&item).expect("Insert failed");

//     let item2 = GroceryItem { 
//     id: 0, // ignored, MySQL auto-increments
//     name: "appless".into(),
//     quantity: 7,
// };

// repo.insert(&item2).expect("Insert failed");


//     // Retrieve all items
//     let items = repo.get_all().expect("Query failed");

//     println!("Grocery List:");
//     for i in items {
//         println!("{} (Qty: {})", i.name, i.quantity);
//     }
// }