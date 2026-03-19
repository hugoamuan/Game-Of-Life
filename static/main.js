// ** Import from /pkg/ since we need the raw wasm binary
import init, { Universe, wasm_memory } from "../pkg/lab3.js";

const CELL_SIZE = 10; // px

let animationId = null; // null = not running

// Universe instance and it's dimensions
let universe;
let width;
let height;
let memory; // wasm memory reference

const canvas = document.getElementById("automaton");
const canvas_context = canvas.getContext("2d");

// Define numeric constants matching the Cell enum
const DEAD = 0;
const ALIVE = 1;
const DYING = 2;

function drawCells() {
  // get a ptr to the cell buffer in Rust
  const cellsPtr = universe.cells_ptr();

  // Look at rust cells as a JS array of numbers
  // cell is represented as [repr(u8)] so we must match the size
  // memory.buffer is the entire WebAssembly linear memory; 
  // cellsPtr is the byte offset which signifies the start of the cells vector block
  const cells = new Uint8Array(memory.buffer, cellsPtr, width * height);

  // Clear previous tick
  canvas_context.clearRect(0, 0, canvas.width, canvas.height);

  // Loop through universe dimensions
  for (let row = 0; row < height; row++) {
    for (let col = 0; col < width; col++) {

      // Convert 2D row/col to 1D array index
      const idx = row * width + col;
    
      // Check the cell's state at current idx
      const cellState = cells[idx];

      canvas_context.fillStyle = cellState === ALIVE ? "black" :
                      cellState === DYING ? "red" :
                      "white";

    // Draw a filled rectangle for this cell
      canvas_context.fillRect(col * CELL_SIZE, row * CELL_SIZE, CELL_SIZE, CELL_SIZE);
    }
  }
}

// Main render loop (advance universe -> redraw screen -> loop)
function renderLoop() {
  universe.tick();
  drawCells(); 
  animationId = requestAnimationFrame(renderLoop);
}

// Start/Stop button handler
function start() {
  if (animationId === null) {
    renderLoop();
    document.getElementById("start").textContent = "Stop";
  } else {
    cancelAnimationFrame(animationId);
    animationId = null;
    document.getElementById("start").textContent = "Start";
  }
}

// Single tick (no loop)
function step() {
  if (animationId === null) {
    universe.tick();
    drawCells();
  }
}

async function main() {
  // Initialize WASM 
  await init("../pkg/lab3_bg.wasm");

  memory = wasm_memory();

  // Create the universe
  universe = Universe.new();
  width = universe.width();
  height = universe.height();

  // Match canvas dimensions with universe
  canvas.width = width * CELL_SIZE;
  canvas.height = height * CELL_SIZE;

  // initial state
  drawCells();

  // Add event listeners **after WASM is ready**
  document.getElementById("start").addEventListener("click", start);
  document.getElementById("step").addEventListener("click", step);
}

main();
