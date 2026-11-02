#[cfg(test)]
mod tests {
    use crate::fire::*;

    #[test]
    fn test_pack_unpack() {
        for high in 0..16 {
            for low in 0..16 {
                let packed = pack(high, low);
                let (h, l) = unpack(packed);

                assert_eq!(h, high);
                assert_eq!(l, low);
            }
        }
    }

    #[test]
    fn test_framebuffer() {
        let mut fb = FireFrameBuffer::new(4, 2);

        // Row 0
        fb.set2d(0, 0, 1);
        fb.set2d(1, 0, 2);
        fb.set2d(2, 0, 3);
        fb.set2d(3, 0, 4);

        // Row 1
        fb.set2d(0, 1, 5);
        fb.set2d(1, 1, 6);
        fb.set2d(2, 1, 7);
        fb.set2d(3, 1, 8);

        for (y, expected) in [[1, 2, 3, 4], [5, 6, 7, 8]].iter().enumerate() {
            for (x, &value) in expected.iter().enumerate() {
                assert_eq!(fb.get2d(x, y), value);
            }
        }
    }

    #[test]
    fn test_odd_width() {
        let mut fb = FireFrameBuffer::new(3, 2);

        for y in 0..2 {
            for x in 0..3 {
                fb.set2d(x, y, (y * 3 + x + 1) as u8);
            }
        }

        assert_eq!(fb.get2d(0, 1), 4);
        assert_eq!(fb.get2d(1, 1), 5);
        assert_eq!(fb.get2d(2, 1), 6);
    }
    #[test]
    fn test_set_row() {
        // Even-width framebuffer
        let mut fb = FireFrameBuffer::new(4, 3);

        fb.set_row(1, 0xA);

        for x in 0..4 {
            assert_eq!(fb.get2d(x, 1), 0xA);
        }

        // Ensure other rows weren't modified
        for x in 0..4 {
            assert_eq!(fb.get2d(x, 0), 0);
            assert_eq!(fb.get2d(x, 2), 0);
        }
    }

    #[test]
    fn test_set_row_odd_width() {
        let mut fb = FireFrameBuffer::new(3, 2);

        fb.set_row(0, 0xB);
        fb.set_row(1, 0x5);

        for x in 0..3 {
            assert_eq!(fb.get2d(x, 0), 0xB);
            assert_eq!(fb.get2d(x, 1), 0x5);
        }
    }
}
