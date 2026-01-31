use axstd::ptr;
use sg200x_bsp::gpio::{Direction, GPIO, GPIOPin, GPIOPort};
use sg200x_bsp::i2c::{I2c, I2cInstance};
use sg200x_bsp::pinmux::{self, Pinmux};
use axstd::sync::Mutex;
use axstd::sync::LazyLock;

const SNSR_I2C_ADDR: u8 = 0x29;
const GC4653_CHIP_ID_ADDR_H: u16 = 0x03f0;
const GC4653_CHIP_ID_ADDR_L: u16 = 0x03f1;

// pub static I2C4: LazyLock<Mutex<I2c>> = LazyLock::new(|| Mutex::new(I2c::new(I2cInstance::I2c4)));

struct Clock {
    sync_set: u32,
    pre_div_sel: u32,
    post_div_sel: u32,
    sel_mode: u32,
    div_sel: u32,
    ictrl: u32,
}

// const clk: Clock = Clock {
//     sync_set: todo!(),
//     pre_div_sel: todo!(),
//     post_div_sel: todo!(),
//     sel_mode: todo!(),
//     div_sel: todo!(),
//     ictrl: todo!(),
// };

pub fn init() {
    let pinmux = Pinmux::new();
    pinmux.set_camera();
    // RTCSYS_GPIO(PWR_GPIO1)
    let rst_pin = GPIOPin::with_port(GPIOPort::RTCSysGPIO, 1);
    rst_pin.set_direction(Direction::Output);
    // https://github.com/sipeed/LicheeRV-Nano-Build/blob/d4003f15b35d43ad4842f427050ab2bba0114fa5/osdrv/interdrv/v2/cif/chip/mars/cif.c#L2349C12-L2349C31
    rst_pin.set(true);

    let clk_div = 0;
    let sync_set = 0;
    // 使用 unsafe 块包裹所有硬件操作
    unsafe {
        // 1. 设置 0x03002800 的第 16 位
        mmio_set_bit(0x03002800 as *mut u32, 16);

        // udelay(100);

        // 2. 清除 0x03002030 的第 29 位 (enable camp0pll clk source)
        mmio_clear_bit(0x03002030 as *mut u32, 29);

        // 3. 写入分频系数到 0x030020F8
        let div_val = (clk_div << 16) | 0x09;
        mmio_write(0x030020F8 as *mut u32, div_val);

        // 4. 设置 0x03002840 的第 5 位 (set sync source en)
        mmio_set_bit(0x03002840 as *mut u32, 5);
    }

    // 如果开启 pll
    unsafe {
        // 1. 写入 Sync Set
        // mmio_write(0x03002884 as *mut u32, clk.sync_set);
        mmio_write(0x03002884 as *mut u32, 0x24AAAAAB);


        // 2. 翻转 Sync SW 的第 0 位 (value ^= 0x01)
        mmio_toggle_bit(0x03002880 as *mut u32, 0);

        // 3. 组合并写入 CSR 寄存器
        // let csr_value = clk.pre_div_sel
        //     | (clk.post_div_sel << 8)
        //     | (clk.sel_mode << 15)
        //     | (clk.div_sel << 17)
        //     | (clk.ictrl << 24);
        // mmio_write(0x03002818, csr_value);
        // /* set csr */
        // value = clk->pre_div_sel |
        //     (clk->post_div_sel << 8) |
        //     (clk->sel_mode << 15) |
        //     (clk->div_sel << 17) |
        //     (clk->ictrl << 24);
        // iowrite32(value, ioremap(0x03002818, 0x4));
        mmio_write(0x03002818 as *mut u32, 0x00168101);

        // 4. 清除 PWD 的第 12 位 (value &= ~(1<<16))
        mmio_clear_bit(0x03002800 as *mut u32, 16);

        // 5. 延时
        // udelay(100);
    }

    let ref mut buf = [0u8; 8];
    let mut i2c = I2c::new(I2cInstance::I2c4);
    let mut sensor_id: u16 = 0;
    i2c.init(sg200x_bsp::i2c::I2cSpeed::Fast);
    i2c.read(SNSR_I2C_ADDR, &mut buf[..1]).unwrap();
    println!("{:#x?}", GC4653_CHIP_ID_ADDR_H.to_be_bytes());
    // i2c.write(SNSR_I2C_ADDR,   &GC4653_CHIP_ID_ADDR_H.to_be_bytes()).unwrap();
    i2c.write_read(
        SNSR_I2C_ADDR,
        &GC4653_CHIP_ID_ADDR_H.to_be_bytes(),
        &mut buf[..1],
    )
    .unwrap();
    i2c.write_read(
        SNSR_I2C_ADDR,
        &GC4653_CHIP_ID_ADDR_L.to_be_bytes(),
        &mut buf[1..2],
    )
    .unwrap();
    let sensor_id: u16 = u16::from_be_bytes(buf[..2].try_into().unwrap());
    println!("buf addr: {:#x?}", buf);
    println!("sensor id: {:#x}", sensor_id);
}

// 辅助函数：封装 unsafe 操作
unsafe fn mmio_set_bit(addr: *mut u32, bit: u8) {
    let val = ptr::read_volatile(addr);
    ptr::write_volatile(addr, val | (1 << bit));
}

unsafe fn mmio_clear_bit(addr: *mut u32, bit: u8) {
    let val = ptr::read_volatile(addr);
    ptr::write_volatile(addr, val & !(1 << bit));
}

unsafe fn mmio_write(addr: *mut u32, val: u32) {
    ptr::write_volatile(addr, val);
}

unsafe fn mmio_toggle_bit(addr: *mut u32, bit: u8) {
    let mut val = ptr::read_volatile(addr);
    val = val ^ (1 << bit);
    mmio_write(addr, val);
}
