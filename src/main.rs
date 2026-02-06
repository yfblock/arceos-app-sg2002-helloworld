#![cfg_attr(feature = "axstd", no_std)]
#![cfg_attr(feature = "axstd", no_main)]

extern crate axplat_riscv64_sg2002;

#[macro_use]
extern crate axstd;

pub mod gc4653;
pub mod ssd1306;
pub mod sts3215;
pub mod utils;
pub mod pwm_demo; 
// pub mod wifi;

use crate::utils::hexdump;
use core::time::Duration;

use axstd::os::arceos::modules::axhal::mem::pa;
use axstd::os::arceos::modules::axhal::mem::phys_to_virt;
use axstd::os::arceos::modules::axhal::mem::va;
use axstd::os::arceos::modules::axhal::mem::virt_to_phys;
use axstd::os::arceos::modules::axlog::debug;
use axstd::vec::Vec;
#[cfg(feature = "axstd")]
use axstd::{print, println};
use sg200x_bsp::i2c::I2cInstance;
use sg200x_bsp::i2c::I2cSpeed;
use sg200x_bsp::pinmux::FMUX_SD1_CLK;
use sg200x_bsp::pinmux::FMUX_SD1_CMD;
use sg200x_bsp::pinmux::Pinmux;
use sg200x_bsp::pwm::PwmInstance;
use sg200x_bsp::pwm::PwmChannel;
use sg200x_bsp::pwm::PwmMode;
use sg200x_bsp::{
    gpio::{Direction, GPIOPort},
    sdmmc,
};

#[cfg_attr(feature = "axstd", unsafe(no_mangle))]
fn main() {
    println!("Hello, world!");
    // let pinmux = Pinmux::new();
    // pinmux.set_pwm_7();
    // let gpio = sg200x_bsp::gpio::GPIO::new(GPIOPort::GPIO0);
    //
    // let mut pwm7 = sg200x_bsp::pwm::Pwm::new(PwmInstance::Pwm1);
    // pwm7.configure_channel_raw(
    //     sg200x_bsp::pwm::PwmChannel::Channel3,
    //     1000,
    //     100,
    //     sg200x_bsp::pwm::PwmPolarity::ActiveHigh,
    // );
    //
    // pwm7.set_mode(PwmChannel::Channel3, PwmMode::Continuous);
    // // 使能 IO 输出
    // pwm7.enable_output(PwmChannel::Channel3);
    //
    // // 启动 PWM 输出
    // pwm7.start(PwmChannel::Channel3);
    // wifi::init();

    gc4653::init();

    utils::button_init();
    utils::wait_button_press();

    let sdmmc = sg200x_bsp::sdmmc::init().unwrap();
    let mut buffer = [0; 512 * 6];
    sdmmc.clk_en(true);
    sdmmc.read_block(0, &mut buffer);
    // pwm7.configure_channel_raw(
    //     sg200x_bsp::pwm::PwmChannel::Channel3,
    //     1000,
    //     400,
    //     sg200x_bsp::pwm::PwmPolarity::ActiveHigh,
    // );
    // pwm7.restart(PwmChannel::Channel3);
    // sdmmc.read_block_sdma(0, virt_to_phys(va!(buffer.as_ptr() as usize)).into(), (buffer.len() / 512) as _);
    // sg200x_bsp::sdmmc::read_block(0, &mut buffer);
    hexdump(&buffer, 0x0);
    // sg200x_bsp::sdmmc::read_block(1, &mut buffer);
    // hexdump(&buffer, 0x200);
}
