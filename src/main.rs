use sysinfo::System;
use std::process;
use nix::sys::uio::{process_vm_readv};
use nix::sys::uio::RemoteIoVec;
use nix::unistd::Pid;
use std::io::{IoSliceMut};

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
    if candidate_pids.is_empty() {
        println!("No Process found");
        process::exit(1);
    }

    // Get the biggest parent pid as wine would be the smaller parent pid
    let mut raw_pid = candidate_pids[0];
    for &i in candidate_pids.iter(){
        if i > raw_pid{
            raw_pid = i;
        }
    }
    let game_pid = Pid::from_raw(raw_pid);
    println!("Game PID = {}", game_pid);

    
    let mut raw_buffer: [u8; 1024] = [0; 1024];
    let mut local_iov = [IoSliceMut::new(&mut raw_buffer)];
    let remote_iov = [RemoteIoVec{base: 0xd66b34, len: 1024}]; // arbitrary base found by inspecting memory manually
    match process_vm_readv(game_pid, &mut local_iov, &remote_iov){
        Ok(bytes) => {
        println!("Read {} bytes", bytes);
        }
        Err(e) => {
        eprintln!("Failed to read memory: {}", e);
        }
    }
    
}
