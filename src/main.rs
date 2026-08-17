mod product;
mod warehouse;
mod roles;
mod store;
mod management_system;
mod file_storage; 

use std::char::ToLowercase;
use std::clone;
use std::io::{self, Write};
use crossterm::style::Stylize;
use product::Product;
use serde::de::value;
use uuid::Uuid;
use warehouse::Warehouse;
use roles::role::Role;
use roles::admin::Admin;
use roles::user::User;
use roles::worker::{Shifts, Worker};
use colored::*;
use prettytable::{row, cell, Table};

use crate::file_storage::load_storage;
use crate::management_system::Manager;
use crate::store::Store;
use crossterm::{execute, terminal::{Clear, ClearType}, cursor::{MoveUp, MoveToColumn}};

fn main() {

    println!("");
    println!("");
    println!("{}", format!("============ Store Management System =============").blue().bold());
    println!("");
    println!("");
    println!("{}", format!("_OPEN STORES_").dark_yellow().bold());

    let storage = load_storage();

    if storage.is_empty(){
        println!("");
        println!("{}", format!("================").red());
        println!("{}", format!("No stores initailized").red());
        println!("{}", format!("=======").red());
        println!("");
    }else {
        // println!("");
        let mut table = Table::new();

        table.add_row(row!["ID", "STORE NAME", "STORE OWNER"]);

        for (id, store) in storage{
            let store_name = store.name;
            let store_owner = store.admin.name;

            table.add_row(row![id, &store_name, &store_owner]);
        }
        table.printstd();
    }

    println!("");
    
    'main: loop {
        
        println!("");
        println!("{}", format!("ROLE").bold().black());
        println!("==");
        println!("{}", format!("(A)dmin  ---  (U)ser  ---  (W)orker").bold());
        
        println!("");
        let mut choice_input = String::new();
        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
        let choice_input = choice_input.trim();
        
        match choice_input {
            "A" => {
                let mut choice_input = String::new();
                print!("{}", "Do you own a store. Y/n   ".dimmed());
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                let answer = choice_input.trim();

                if answer.to_lowercase() == "n" {
                    println!("");
                    println!("");
                    println!("{}", format!("Create store").yellow().bold());
                    println!("====");
                    println!("");
        
                    print!("{}", format!("Store Name: ").dimmed());
                    let mut choice_input = String::new();
                    io::stdout().flush().unwrap();
                    io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                    let store_name = choice_input.trim();
        
                    print!("{}", format!("Your Name: ").dimmed());
                    let mut choice_input = String::new();
                    io::stdout().flush().unwrap();
                    io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                    let admin_name = choice_input.trim();
        
                    let new_store = Store::new(admin_name, store_name);
        
                    println!("");
                    println!("{}", format!("New store created").green());
                    println!("{}", format!("Name: {}, ID: {}", store_name, new_store.id).dimmed());
                    println!("");
        
                    println!("Your ID, keep it secret");
                    println!("{}", format!("{}", new_store.admin.id).dimmed());
                    println!("==============");
                    println!("");
                }else if answer.to_lowercase() == "y" {

                    print!("{}", "Provide your ID   ".dimmed());
                    let mut choice_input = String::new();
                    io::stdout().flush().unwrap();
                    io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                    let personal_id: Uuid = choice_input.trim().parse().unwrap();
                    
                    print!("{}", "Provide your store ID   ".dimmed());
                    let mut choice_input = String::new();
                    io::stdout().flush().unwrap();
                    io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                    let store_id: Uuid = choice_input.trim().parse().unwrap();
                    
                    let mut manager = Manager::new();
                    
                        if let Some(store) = manager.collections.get_mut(&store_id) {
                            'admin_store: loop {
                            if personal_id != store.admin.id {
                                break 'admin_store;
                            }else {
                                println!("");
                                println!("Welcome {}", format!("{}", store.admin.name).dark_yellow());

                                println!("");
                                println!("=======");
                                println!("{}", format!("(A)dd product").dark_blue().bold());
                                println!("{}", format!("(R)emove product").dark_blue().bold());
                                println!("{}", format!("(L)ist products").dark_blue().bold());
                                println!("{}", format!("(V)iew products").dark_blue().bold());
                                println!("{}", format!("(E)mploy applicants").dark_blue().bold());
                                println!("{}", format!("(B)ack").dark_blue().bold());
                                println!("===");

                                let mut choice_input = String::new();
                                io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                let admin_name = choice_input.trim();

                                match admin_name {
                                    "A" => {
                                        println!("Product Name");
                                        let mut choice_input = String::new();
                                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                        let product_name = choice_input.trim();

                                        println!("Product Price");
                                        let mut choice_input = String::new();
                                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                        let product_price: u32 = choice_input.trim().parse().unwrap();

                                        println!("Quantity");
                                        let mut choice_input = String::new();
                                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                        let product_quantity:Option<u32>  = match choice_input.trim().parse() {
                                            Ok(value) => Some(value),
                                            Err(_) => None
                                        };

                                        match store.add_product(product_name, product_price, product_quantity) {
                                            Ok(_) => {
                                                println!("");
                                                println!("{}", format!("========").green());
                                                println!("{}", format!("Product added").green());
                                                println!("{}", format!("===").green());
                                                println!("");
                                            },
                                            Err(e) => {
                                                println!("");
                                                println!("{}", format!("========").red());
                                                println!("{}", format!("{}", e).red());
                                                println!("{}", format!("===").red());
                                                println!("");
                                            }
                                        }

                                    },
                                    "R" => {
                                        println!("");
                                        println!("Product ID");
                                        let mut choice_input = String::new();
                                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                        let product_id: Uuid = choice_input.trim().parse().unwrap();

                                        store.remove_product(product_id);
                                        println!("");
                                        println!("{}", format!("=======").red());
                                        println!("{}", format!("Product Removed").red());
                                        println!("{}", format!("===").red());
                                        println!("");
                                    },
                                    "L" => {
                                        println!("PRODUCTS");

                                        let products = store.list_products();

                                        match products {
                                            Ok(products) => {
                                                let mut table = Table::new();

                                                table.add_row(row!["ID", "STORE NAME", "STORE OWNER"]);

                                                for (index, product) in products.iter().enumerate() {
                                                    let index = index + 1;
                                                    table.add_row(row![index, product.id, product.name]);
                                                }

                                                table.printstd();
                                            },
                                            Err(e) => println!("{}", e)
                                        }
                                    }
                                    "V" => {
                                        println!("");
                                        
                                        match store.view_applicants() {
                                            Ok(all_applicants) => {
                                                let mut table = Table::new();

                                                table.add_row(row!["S/N", "APPLICANT ID", "APPLICANT NAME"]);

                                                for (index, application) in all_applicants.iter().enumerate() {
                                                    table.add_row(row![index, application.get_id() , application.get_name()]);
                                                }

                                                table.printstd();
                                            },
                                            Err(_) => {
                                                println!("");
                                                println!("{}", format!("=========").red());
                                                println!("{}", format!("== No Applicants ==").red());
                                                println!("{}", format!("====").red());
                                                println!("");
                                            }
                                        };
                                    },
                                    "E" => {
                                        println!("{}", format!("Do you want to employ (A)ll or (S)ingle applicants").dimmed());
                                        let mut choice_input = String::new();
                                        io::stdout().flush().unwrap();
                                        io::stdin().read_line(&mut choice_input).expect("Failed to read line");
                                        let employ_input:&str = choice_input.trim();

                                        match employ_input {
                                            "A" => {
                                                match store.employ_all_applicants() {
                                                    Ok(_) => {
                                                        println!("");
                                                        println!("{}", format!("All applicants employed").green());
                                                    },
                                                    Err(e) => {
                                                        println!("");
                                                        println!("");
                                                        println!("{}", format!("=========").red());
                                                        println!("{}", format!("{}", e).red());
                                                        println!("{}", format!("====").red());
                                                    }
                                                } 
                                                
                                            },
                                            "S" => {
                                                println!("");
                                                println!("Select an applicant to employ");

                                                'applicant_selection: loop {

                                                    if store.application.is_empty() {
                                                        println!("");
                                                        println!("");
                                                        println!("{}", format!("========").red());
                                                        println!("No Applicant");
                                                        println!("{}", format!("===").red());
                                                        println!("");
                                                        break 'applicant_selection;
                                                    }

                                                    print!("{}", format!("Applicant ID: ").dimmed());
                                                    let mut choice_input = String::new();
                                                    io::stdout().flush().unwrap();
                                                    io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                                    let applicant_id:Uuid = choice_input.trim().parse().unwrap();

                                                    print!("{}", format!("Applicant Name: ").dimmed());
                                                    let mut choice_input = String::new();
                                                    io::stdout().flush().unwrap();
                                                    io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                                                    let applicant_name:&str = choice_input.trim();

                                                    match store.empploy_an_applicant(applicant_id, applicant_name){
                                                        Ok(_) => {
                                                            println!("{}", format!("Applicant employed"));
                                                            break 'applicant_selection
                                                        },
                                                        Err(e) => println!("{}", e)
                                                    }
                                                }
                                            },
                                            _ => {
                                                println!("{}", format!("Invalid Input").red())
                                            }
                                        }
                                    },
                                    "B" => {
                                        break 'admin_store
                                    }
                                    _ => {
                                        println!("{}", format!("Invalid Input").red())
                                    }
                                }
                            }
                            }
                        }
                    }

            },
            "W" => {
                
            },
            "U" => {
                println!("");

                let storage = load_storage();

                for (store_count, (id, store)) in storage.iter().enumerate(){
                    let store_name = &store.name;
                    // let store_owner = store.admin.name;
                    let products = &store.warehouse.products;

                    println!("");
                    println!("=================");
                    println!("Store {}", store_count + 1);
                    println!("STORE ID: {}", id);
                    println!("STORE NAME: {}", store_name);
                    println!("PRODUCTS");
                    if products.is_empty() {
                        println!("{}", format!("No products yet").red());
                        println!("=================");
                    }else {
                        for (num, product) in products.iter().enumerate() {
                            println!("{} {:?}", num + 1, product.name)
                        }
                    println!("=================");
                    }

                }

                println!("");
                println!("");
                println!("(A)pply as a worker or (B)uy product");

                println!("");
                print!("{}", format!("YOUR NAME: ").dimmed());
                let mut choice_input = String::new();
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                let name_input:&str  = choice_input.trim();

                let user = User::new(name_input);

                println!("");
                print!("{}", format!("(A)pply or (B)uy product: ").dimmed());
                let mut choice_input = String::new();
                io::stdout().flush().unwrap();
                io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                let choice = choice_input.trim();

                match choice {
                    "A" => {
                        println!("");
                        print!("{}", format!("Input Store ID: ").dimmed());
                        let mut choice_input = String::new();
                        io::stdout().flush().unwrap();
                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                        let id_input: Uuid = choice_input.trim().parse().unwrap();

                        println!("Your ID (keep this safe): {}", id_input);
                        match user.apply(id_input){
                            Ok(_) => {
                                println!("");
                                println!("");
                                println!("{}", format!("Successfully applied").green());
                                println!("");
                            }
                            Err(e) => {
                                println!("");
                                println!("{}", format!("======").red());
                                println!("{}", format!("{}", e).red());
                                println!("{}", format!("======").red());
                                println!("");
                            }
                        };
                    },
                    "B" => {
                        println!("");

                        print!("{}", format!("PRODUCT: ").dimmed());
                        let mut choice_input = String::new();
                        io::stdout().flush().unwrap();
                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                        let product_input:&str = choice_input.trim();

                        print!("{}", format!("STORE ID: ").dimmed());
                        let mut choice_input = String::new();
                        io::stdout().flush().unwrap();
                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                        let id_input: Uuid = choice_input.trim().parse().unwrap();

                        print!("{}", format!("QUANTITY: ").dimmed());
                        let mut choice_input = String::new();
                        io::stdout().flush().unwrap();
                        io::stdin().read_line(&mut choice_input).expect("Faileed to read line");
                        let quantity_input:u32  = choice_input.trim().parse().unwrap();

                        match user.buy(id_input, product_input, quantity_input) {
                            Ok(_) => {
                                println!("");
                                println!("{}", format!("Purchase successful"));
                                println!("");
                            },
                            Err(e) => {
                                println!("");
                                println!("{}", format!("======="));
                                println!("{}", format!("{}", e).red());
                                println!("{}", format!("==="));
                                println!("");
                                
                            }
                        }
                    },
                    _ => {

                    }
                }

                println!("");
                println!("");

            },
            _ => {

            }
        }
    }
}

