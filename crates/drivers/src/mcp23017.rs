//! MCP23017 chip driver: 16 GPIO pins over I2C bus, split into two 8-pin ports.
//!
//! Methods target a specific port and the nth bit of the mask corresponds to the nth pin on the
//! port (i.e. the least significant bit corresponds to pin 0).
//!
//! Datasheet: <https://www.microchip.com/en-us/product/mcp23017>

use embedded_hal::i2c::I2c;

/// Registers in ``IOCON.BANK = 0`.
#[repr(u8)]
enum Register {
    /// Pin direction register: 1 = input, 0 = output.
    Iodir = 0x00,
    /// Internal pull-ups on input pins: 1 = pull-up enabled
    Gppu = 0x0C,
    /// Pin values
    ///
    /// Reading gives the port pin values. Writing modifies the OLAT register.
    Gpio = 0x12,
}

const PIN7: u8 = 1 << 7;

/// Chip's 8-bit ports.
pub enum Port {
    A,
    B,
}

impl Register {
    /// The register's address for a port. Port A register addresses are always followed by the port B equivalent when `IOCON.BANK = 0`.
    fn address(self, port: &Port) -> u8 {
        match port {
            Port::A => self as u8,
            Port::B => self as u8 + 1,
        }
    }
}

/// An MCP23017 on an I2C bus.
pub struct Chip<Bus> {
    bus: Bus,
    address: u8,
}

impl<Bus: I2c> Chip<Bus> {
    /// A chip that responds to `address`, as defined by pins A0-A2.
    ///
    /// # Panics
    ///
    /// If `address` is outside the 0x20-0x27 range.
    pub fn new(bus: Bus, address: u8) -> Self {
        assert!(
            (0x20..=0x27).contains(&address),
            "MCP23017 addresses are required to be in range 0x20–0x27, got {address:#04x}"
        );
        Self { bus, address }
    }

    /// Sets which pins of `port` are outputs and which ones are inputs.
    ///
    /// # Panics
    ///
    /// If pin 7 is set as an input, since that pin only works as an output.
    pub fn set_outputs(&mut self, port: Port, output_pin_mask: u8) -> Result<(), Bus::Error> {
        assert!(
            output_pin_mask & PIN7 != 0,
            "MCP23017 requires pin 7 to be an output pin"
        );
        self.write_register(Register::Iodir, port, !output_pin_mask)
    }

    /// Enables internal pull-up resistors for pins set in `pullup_mask`.
    pub fn set_pullups(&mut self, port: Port, pullup_mask: u8) -> Result<(), Bus::Error> {
        self.write_register(Register::Gppu, port, pullup_mask)
    }

    /// Reads the value of every pin on `port`.
    pub fn read(&mut self, port: Port) -> Result<u8, Bus::Error> {
        self.read_register(Register::Gpio, port)
    }

    /// Sets the output value of every output pin on `port`. Input pins are ignored.
    pub fn write(&mut self, port: Port, value_mask: u8) -> Result<(), Bus::Error> {
        self.write_register(Register::Gpio, port, value_mask)
    }

    fn read_register(&mut self, register: Register, port: Port) -> Result<u8, Bus::Error> {
        let mut buffer = [0];
        self.bus
            .write_read(self.address, &[register.address(&port)], &mut buffer)?;
        Ok(buffer[0])
    }

    fn write_register(
        &mut self,
        register: Register,
        port: Port,
        value: u8,
    ) -> Result<(), Bus::Error> {
        self.bus
            .write(self.address, &[register.address(&port), value])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use embedded_hal::i2c::ErrorKind;
    use embedded_hal_mock::eh1::i2c::{Mock, Transaction};

    const ADDRESS: u8 = 0x20;

    #[test]
    fn addresses_in_range_are_accepted() {
        for address in [0x20, 0x27] {
            let mut bus = Mock::new(&[]);
            Chip::new(bus.clone(), address);
            bus.done();
        }
    }

    #[test]
    #[should_panic(expected = "0x20–0x27")]
    fn address_below_range_panics() {
        Chip::new(Mock::new(&[]), 0x1F);
    }

    #[test]
    #[should_panic(expected = "0x20–0x27")]
    fn address_above_range_panics() {
        Chip::new(Mock::new(&[]), 0x28);
    }

    #[test]
    fn set_outputs_writes_to_iodir_inverted() {
        let port = Port::B;
        let mut bus = Mock::new(&[Transaction::write(
            ADDRESS,
            vec![Register::Iodir.address(&port), 0b01100000],
        )]);
        let _ = Chip::new(bus.clone(), ADDRESS).set_outputs(port, 0b10011111);
        bus.done();
    }

    #[test]
    #[should_panic(expected = "pin 7")]
    fn panics_if_pin_7_is_set_as_input() {
        let _ = Chip::new(Mock::new(&[]), ADDRESS).set_outputs(Port::A, 0b00011111);
    }

    #[test]
    fn set_pullups_writes_to_gppu() {
        let port = Port::B;
        let mut bus = Mock::new(&[Transaction::write(
            ADDRESS,
            vec![Register::Gppu.address(&port), 0b01100000],
        )]);
        let _ = Chip::new(bus.clone(), ADDRESS).set_pullups(port, 0b01100000);
        bus.done();
    }

    #[test]
    fn read_reads_from_gpio() {
        let port = Port::A;
        let mut bus = Mock::new(&[Transaction::write_read(
            ADDRESS,
            vec![Register::Gpio.address(&port)],
            vec![0b01100110],
        )]);
        let value = Chip::new(bus.clone(), ADDRESS).read(port).unwrap();
        assert_eq!(value, 0b01100110);
        bus.done();
    }

    #[test]
    fn write_writes_to_gpio() {
        let port = Port::A;
        let mut bus = Mock::new(&[Transaction::write(
            ADDRESS,
            vec![Register::Gpio.address(&port), 0b01100110],
        )]);
        Chip::new(bus.clone(), ADDRESS)
            .write(port, 0b01100110)
            .unwrap();
        bus.done();
    }

    #[test]
    fn read_returns_bus_errors() {
        let port = Port::A;
        let mut bus = Mock::new(&[Transaction::write_read(
            ADDRESS,
            vec![Register::Gpio.address(&port)],
            vec![0],
        )
        .with_error(ErrorKind::Other)]);
        let result = Chip::new(bus.clone(), ADDRESS).read(port);
        assert_eq!(result, Err(ErrorKind::Other));
        bus.done();
    }
}
