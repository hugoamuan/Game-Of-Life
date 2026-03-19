use wasm_bindgen::prelude::*; // interface between Rust <-> WebAsm <-> JavaScript
use js_sys::Math; // Direct binding to Math class JavaScript.

// This code  will be compiled to wasm and called from JavaScript, rather than running as a stand-alone rust program.
// Functions marked with #[wasm_bindgen] allows them to be callable from javascript
// Expose wasm linear memory so that JS can read cell states directly.
#[wasm_bindgen]
pub fn wasm_memory() -> wasm_bindgen::JsValue {
    wasm_bindgen::memory()
}

// Each cell can be in one of 3 states: dead, alive, or dying.
#[wasm_bindgen]
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
#[repr(u8)] // Store enum as a single byte (0,1,2)
pub enum Cell {
    Dead = 0,
    Alive = 1,
    Dying = 2,
}

// Universe is a grid of cells 
#[wasm_bindgen]
pub struct Universe {
    cells: Vec<Cell>,  // The cells represented as 1D
    width: u32,        // number of columns
    height: u32,       // number of rows
}


// Implement Universe functionalities
#[wasm_bindgen]
impl Universe {

    // Create a new "Universe" with random dead/alive cells.
    pub fn new() -> Universe {
        let width = 64;
        let height = 64;

        let mut cells = Vec::with_capacity((width * height) as usize); 

        // Fill the universe randomly with dead/alive cells (50% chance)
        for _ in 0..width * height {
            let is_alive = Math::random() < 0.5;
            cells.push(if is_alive { Cell::Alive } else { Cell::Dead });
        }

        Universe { width, height, cells }
    }

    // Get method for universe' width
    pub fn width(&self) -> u32 {
        self.width
    }

    // Get method for universe' height
    pub fn height(&self) -> u32 {
        self.height
    }

    // Return a raw pointer to the cells Vector in wasm memory
    pub fn cells_ptr(&self) -> *const Cell {
        self.cells.as_ptr() // JavaScript uses this ptr with wasm memory buffer (entire ln memory of wasm module) to access cell states directly.
    }

    // Convert 2d pos to 1d vector index (col 2, row 1 = ((1 * 3 + 2) = 5)
    //        0   1   2   
    //   | ------------
    // 0 |    0   1   2
    //   | ------------
    // 1 |    3   4   5 
    //   | ------------
    // 2 |    6   7   8
    pub fn get_index(&self, row: u32, col: u32) -> usize {
        (row * self.width + col) as usize
    }

    // Count how many living neighbors a cell has
    pub fn count_live_neighbours(&self, row: u32, col: u32) -> u8 {
        let mut count: u8 = 0;

        //  1 2 3    [-1, 0, 1] states possible steps we can take in a direction.
        //  4 x 5        -1 = go one step up/left           0 = Do not move in that direction
        //  6 7 8         1 = go one step down/right
        for delta_row in [-1, 0, 1] {
            for delta_col in [-1, 0, 1] {
                // (0,0) skip this step since it's the cell itself
                if delta_row == 0 && delta_col == 0 {
                    continue;
                }

                let neighbor_row = row as i32 + delta_row;
                let neighbor_col = col as i32 + delta_col;

                // Make sure neighbour still inside the grid.
                if neighbor_col >= 0 && neighbor_col < self.width as i32 &&
                   neighbor_row >= 0 && neighbor_row < self.height as i32 {
                    
                    // Convert (row, col) to index through the 1D array
                    let idx = self.get_index(neighbor_row as u32, neighbor_col as u32);
            
                    if self.cells[idx] == Cell::Alive {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    // Advance the universe state by one tick (think of games 60tick csgo = game state updates every 60 seconds)
    pub fn tick(&mut self) {

        // Make a copy of current state to compute new state.
        let mut next = self.cells.clone();

        // Loop through all cells
        for r in 0..self.height {
            for c in 0..self.width {
                let index = self.get_index(r, c);
                let cell = self.cells[index];
                let live_neighbors = self.count_live_neighbours(r, c);

                // Apply universe rules
                next[index] = match cell {
                    Cell::Alive => Cell::Dying,
                    Cell::Dying => Cell::Dead,
                    Cell::Dead => {
                        if live_neighbors == 2 {
                            Cell::Alive
                        } else {
                            Cell::Dead
                        }
                    }
                };
            }
        }

        // Update universe w/ new state
        self.cells = next;
    }
}

