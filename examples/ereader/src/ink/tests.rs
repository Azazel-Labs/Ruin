use super::*;

struct Said(Vec<(Area, Refresh)>);

impl Screen for Said {
    fn size(&self) -> (u32, u32) {
        (100, 100)
    }

    fn show(&mut self, _: &Sheet, area: Area, refresh: Refresh) -> Result<(), String> {
        self.0.push((area, refresh));
        Ok(())
    }
}

#[test]
fn what_differs_is_all_that_changes() {
    let mut ink = Ink::new((100, 100));
    let mut said = Said(Vec::new());
    let mut pixels = vec![255; 100 * 100 * 4];
    let whole = (0, 0, 100, 100);
    ink.show(&pixels, [whole].into_iter(), &mut said).unwrap();
    ink.show(&pixels, [whole].into_iter(), &mut said).unwrap();
    assert_eq!(said.0.len(), 1, "a page that's the same moves no ink");
    for x in 20..30 {
        pixels[(50 * 100 + x) * 4..][..3].fill(0);
    }
    ink.show(&pixels, [whole].into_iter(), &mut said).unwrap();
    let area = Area {
        x: 20,
        y: 50,
        width: 10,
        height: 1,
    };
    assert_eq!(said.0[1..], [(area, Refresh::Quick)]);
    assert!(ink.settle(&mut said).unwrap());
    assert_eq!(said.0[2..], [(area, Refresh::Gray)]);
    assert!(!ink.settle(&mut said).unwrap());
}

#[test]
fn the_grays_are_the_screens_own() {
    let mut sheet = Sheet::new(16, 1, GRAYS);
    let pixels: Vec<u8> = (0..16u8).flat_map(|i| [i * 17, i * 17, i * 17, 255]).collect();
    sheet.draw(&pixels, GRAYS, sheet.area());
    for x in 0..16 {
        assert_eq!(dot(&sheet, x, 0, Refresh::Gray), x as u8 * 17);
    }
    assert_eq!(dot(&sheet, 7, 0, Refresh::Quick), 0);
    assert_eq!(dot(&sheet, 8, 0, Refresh::Quick), 255);
}
