use clap::{Parser, Subcommand, ValueEnum};
use ipnet::IpNet;

#[derive(Parser)]
#[command(name = "asura")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Mesh {
        #[command(subcommand)]
        action: MeshCommands,
    },
}

#[derive(Subcommand)]
enum MeshCommands {
    Create {
        name: String,

        #[arg(long, value_enum)]
        r#type: NetworkType,

        #[arg(long)]
        subnet: Option<IpNet>,
    },

    List,

    Inspect {
        name: String,
    },

    Delete {
        name: String,
    },
}

#[derive(ValueEnum, Clone, Debug)]
enum NetworkType {
    Static,
    Dynamic,
}

fn mesh_net() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Mesh { action } => {
            match action {
                MeshCommands::Create {
                    name,
                    r#type,
                    subnet,
                } => {
                    println!("Creating network: {}", name);
                    println!("Type: {:?}", r#type);

                    if let Some(subnet) = subnet {
                        println!("Subnet: {}", subnet);
                    }
                }

                MeshCommands::List => {
                    println!("Listing networks...");
                }

                MeshCommands::Inspect { name } => {
                    println!("Inspecting: {}", name);
                }

                MeshCommands::Delete { name } => {
                    println!("Deleting: {}", name);
                }
            }
        }
    }
}