use sysinfo::System;
use std::process;
use nix::sys::uio::{process_vm_readv, process_vm_writev, RemoteIoVec};
use nix::unistd::Pid;
use std::io::{IoSliceMut, IoSlice};
use std::fs;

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

    // read the bytes in game memory
    const BUFFER_SIZE: usize = 255;
    const LOAD_ADDRESS: usize = 0x00400000usize;
    let offset = 0x4352E00;
    let mut raw_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
    let mut local_iov = [IoSliceMut::new(&mut raw_buffer)];
    let remote_iov = [RemoteIoVec{base: LOAD_ADDRESS + offset, len: BUFFER_SIZE}]; 
    match process_vm_readv(game_pid, &mut local_iov, &remote_iov){
        Ok(bytes) => {
        println!("Read {} bytes", bytes);
        }
        Err(e) => {
        eprintln!("Failed to read memory: {}", e);
        }
    };

    print!("Data: ");
    for byte in &raw_buffer {
        print!("{:02X} ", byte);
    }
    println!();

    // load the gsc script into memory
    let gsc_path = "/home/hayden/Code/BOGSCInjector/Bossam_Mod_Menu/PC/maps/mp/_development_dvars.gsc"; 
    let script: Vec<u8> = match fs::read(gsc_path){
        Ok(bytes) => {
        println!("Read gsc script! size: {} bytes", bytes.len());
        bytes
        }
        Err(e) => {
        eprintln!("Failed to read memory: {}", e);
        process::exit(1);
        }
    };

    /*
    let iov = [IoSlice::new(&script)];
    let remote_iov = [RemoteIoVec{base: LOAD_ADDRESS + offset, len: script.len()}]; 
    match process_vm_writev(game_pid, &iov, &remote_iov){
        Ok(bytes) => {
        println!("Wrote {} bytes", bytes);
        }
        Err(e) => {
        eprintln!("Failed to write memory: {}", e);
        }
    }
    */

    let mut written_buffer = vec![0u8; script.len()];
    let mut written_iov = [IoSliceMut::new(&mut written_buffer)];
    match process_vm_readv(game_pid, &mut written_iov, &remote_iov){
        Ok(bytes) => {
        println!("Read {} bytes", bytes);
        }
        Err(e) => {
        eprintln!("Failed to read memory: {}", e);
        }
    };

    
    print!("Data: ");
    for byte in &written_buffer {
        print!("{:02X} ", byte);
    }
    println!();

    //for bytess in &script {
    //    print!("{:02X} ", bytes);
    //}
}
