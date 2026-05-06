use std::env;
use std::fs;
use std::path::Path;
use std::time::SystemTime;

// Configuration
const MAX_AGE_DAYS: u64 = 40; // Consider projects older than 60 days as "old"

fn main() -> std::io::Result<()> {
    // 1. Parse command line arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("Usage: cargo run -- <path_to_search> [--force]");
        println!("Example: cargo run -- ./my_projects");
        return Ok(());
    }

    let target_dir = Path::new(&args[1]);
    
    // Check if the user explicitly typed --force
    let is_dry_run = !args.contains(&String::from("--force"));

    if is_dry_run {
        println!("⚠️  DRY RUN MODE: No files will be actually deleted.");
        println!("⚠️  Run with '--force' to execute deletion.\n");
    }

    println!("Scanning directory: {:?}", target_dir);
    
    // Start the recursive search!
    scan_and_clean(target_dir, is_dry_run)?;

    Ok(())
}

/// Recursively scans directories looking for old node_modules
fn scan_and_clean(dir: &Path, is_dry_run: bool) -> std::io::Result<()> {
    // If we can't read the directory (e.g., permission denied), just skip it safely
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()), 
    };

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        // We only care about directories
        if path.is_dir() {
            let folder_name = entry.file_name();

            if folder_name == "node_modules" {
                // WE FOUND ONE! Let's run our safety checks.
                if is_safe_to_delete(&path)? {
                    if is_dry_run {
                        println!("🗑️  [DRY RUN] Would delete: {:?}", path);
                    } else {
                        println!("💥 Deleting: {:?}", path);
                        // This is the actual deletion command!
                        fs::remove_dir_all(&path)?; 
                    }
                }
                // Don't recurse INSIDE node_modules, that wastes time!
                continue; 
            } 
            
            // Optimization: Don't search inside .git folders
            if folder_name == ".git" {
                continue;
            }

            // If it's a normal folder, recurse into it
            scan_and_clean(&path, is_dry_run)?;
        }
    }

    Ok(())
}

/// The ultimate safety check function
fn is_safe_to_delete(node_modules_path: &Path) -> std::io::Result<bool> {
    // 1. Find the parent directory (the root of the Node project)
    let parent = match node_modules_path.parent() {
        Some(p) => p,
        None => return Ok(false),
    };

    // 2. CONTEXT CHECK: Does a package.json exist here?
    let package_json_path = parent.join("package.json");
    if !package_json_path.exists() {
        return Ok(false); // No package.json? Not a real node project. Abort!
    }

    // 3. AGE CHECK: How old is the package.json?
    let metadata = fs::metadata(&package_json_path)?;
    let modified_time = metadata.modified()?; // Gets the last modified time
    let now = SystemTime::now();

    // Calculate how much time has passed since it was last modified
    if let Ok(duration) = now.duration_since(modified_time) {
        let days_old = duration.as_secs() / (60 * 60 * 24); // Convert seconds to days
        
        if days_old > MAX_AGE_DAYS {
            // It is an old, valid Node project!
            return Ok(true);
        }
    }

    // It exists, but it's not old enough
    Ok(false)
}