import init, * as wasm from 'wasm.js';
const SCALE = 3
const WIDTH = 160
const HEIGHT = 144

let canvas = document.getElementById('canvas')
canvas.width = WIDTH * SCALE
canvas.height = HEIGHT * SCALE

let ctx = canvas.getContext('2d')
ctx.fillStyle = "#FFFFFF"
ctx.imageSmoothingEnabled = false
ctx.fillRect(0, 0, canvas.width, canvas.height)

let anim_frame = 0;

async function run() {
    await init();
    let gb = new wasm.GB();

    document.addEventListener('keydown', (event) => {
        gb.press_button(event, true)
    });

    document.addEventListener('keyup', (event) => {
        gb.press_button(event, false)
    })

    document.getElementById('fileinput').addEventListener('change', async (event) => {
        if (anim_frame != 0) {
            window.cancelAnimationFrame(anim_frame)
        }
        let file = event.target.files[0]
        if (!file) {
            alert("No file selected")
            return
        }
        let fr = new FileReader();
        fr.onload =  function(fre) {
            let buffer = fre.result
            const rom = new Uint8Array(buffer)
            gb.load_rom(rom)
            let title = gb.get_title()
            document.title = `WasmBoy - ${title}`

            mainloop(gb)
        }

        fr.readAsArrayBuffer(file)
    }, false)
}

function mainloop(gb) {
    while (true) {
        let draw_time = gb.tick();
        if (draw_time) {
            gb.draw_screen()
            gb.queue_audio()  // Queue audio samples
            if (SCALE != 1) {
                let ctx = canvas.getContext('2d')
                let imageSmoothingEnabled = false
                ctx.drawImage(canvas, 0, 0, WIDTH, HEIGHT, 0, 0, canvas.width, canvas.height)
            }
            anim_frame = window.requestAnimationFrame(() => {
                mainloop(gb)
            })
            return
        }
    }
}

run().catch(console.error)