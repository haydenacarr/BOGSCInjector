use sysinfo::System;

fn main() {
    let prog_name: &'static str = env!("CARGO_PKG_NAME");
    let version: &'static str = env!("CARGO_PKG_VERSION");
    println!("{prog_name} Version: {version}");

    // Find the game pid
    let mut sys = System::new_all();
    sys.refresh_all();

    // Loop through all processes and find candidates
    let mut candidate_pids: Vec<i32> = Vec::new();
    for(_pid, process) in sys.processes(){
        if process.name().to_string_lossy() == "t6mp.exe" {
            let parent = process.parent();             
            candidate_pids.push(parent.map(|p| p.as_u32() as i32).unwrap_or(0));
        }
    }

    // Get the biggest parent pid as wine would be the smaller parent pid
    let mut game_pid = candidate_pids[0];
    for &i in candidate_pids.iter(){
        if i > game_pid{
            game_pid = i;
        }
    }
    println!("Game PID = {:5}", game_pid);

}
