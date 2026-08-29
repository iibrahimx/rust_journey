// Challenge
// 1.
pub struct Polygon {
    pub name: String,
    // Challenge 2: Make the Polygon's `sides` field private by removing the `pub`
    sides: u32,
    pub visible: bool,
}

// 2.
impl Polygon {
    pub fn new(name: String) -> Self {
        Self {
            name: name,
            sides: 3,
            visible: true,
        }
    }

    // 4. In the `impl Polygon` block add a method named `shape`
    pub fn shape(&self) -> String {
        match self.sides {
            3 => "triangle".to_string(),
            4 => "square".to_string(),
            5 => "pentagon".to_string(),
            _ => "polygon".to_string(),
        }
    }

    // 5. In the `impl Polygon` block add a method named `increment_sides`
    pub fn increment_sides(&mut self) {
        self.sides += 1;
    }

    // Challenge 2: Add a method that you can call to get the value
    // of the `sides` field without directly accessing it
    pub fn sides(&self) -> u32 {
        self.sides
    }
}
