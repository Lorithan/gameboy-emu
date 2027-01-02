pub(super) struct Serial {
    sb: u8,
    sc: u8,
    counter: u8,
    clock_high: bool,
}

impl Serial {
    pub(super) fn dmg_post_boot() -> Self {
        Serial {
            sb: 0,
            sc: 0,
            counter: 0,
            clock_high: false,
        }
    }

    pub(super) fn read_sb(&self) -> u8 {
        self.sb
    }

    pub(super) fn write_sb(&mut self, value: u8) {
        self.sb = value;
    }

    pub(super) fn read_sc(&self) -> u8 {
        self.sc | 0x7E
    }

    pub(super) fn write_sc(&mut self, value: u8) {
        self.sc = value & 0x81;
        self.counter = 0;
        self.clock_high = false;
    }

    pub(super) fn clock_edge(&mut self) -> bool {
        self.clock_high.toggle();
        if self.clock_high {
            return false;
        }

        if self.sc != 0x81 {
            return false;
        }

        self.sb = self.sb << 1 | 1;
        self.counter += 1;

        if self.counter == 8 {
            self.counter = 0;
            self.sc &= !(0x80);
            true
        } else {
            false
        }
    }
}
