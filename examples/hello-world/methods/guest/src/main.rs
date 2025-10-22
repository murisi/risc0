// Copyright 2024 RISC Zero, Inc.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

#![no_main]
//#![no_std]

use risc0_zkvm::guest::env;
use std::ffi::CStr;
use std::ffi::c_char;

risc0_zkvm::guest::entry!(main);

unsafe extern "C" { fn hello() -> u32; }

#[no_mangle]
pub extern "C" fn env_read() -> u64 {
  env::read()
}

#[no_mangle]
pub extern "C" fn env_commit(data: u64) {
  env::commit(&data)
}

#[no_mangle]
pub extern "C" fn checked_mul(a: u64, b: u64) -> u64 {
  a.checked_mul(b).expect("Integer overflow")
}

#[no_mangle]
pub unsafe extern "C" fn panic(ptr: *const c_char) -> u64 {
    panic!("{}", CStr::from_ptr(ptr).to_str().expect("Invalid C string"))
}

fn main() {
    unsafe { hello() };
}
