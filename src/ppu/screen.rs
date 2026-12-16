//! Screen component: the NES picture, displayed with retro-render (wgpu)

use log::error;
use retro_render::{Frame, Palette, Renderer};
use sdl2::video::Window;
use std::cell::RefCell;
use std::rc::Rc;

const SCREEN_WIDTH: u32 = 256;
const SCREEN_HEIGHT: u32 = 240;
/// Initial window size, as a multiple of the NES resolution
const SCALE: u32 = 3;

pub struct Screen {
    // Field order matters: the renderer must be dropped before the window it draws into
    renderer: Renderer<'static>,
    window: Window,
    /// One NES palette index (0-63) per pixel
    pixels: Vec<u8>,
    palette: Palette,
}

impl Screen {
    /// Instantiate Screen component
    pub fn new(sdl_context: Rc<RefCell<sdl2::Sdl>>) -> Screen {
        let video_subsystem = sdl_context.borrow_mut().video().unwrap();
        let window = video_subsystem
            .window("NES", SCALE * SCREEN_WIDTH, SCALE * SCREEN_HEIGHT)
            .position_centered()
            .resizable()
            .build()
            .unwrap();
        let (width, height) = window.drawable_size();
        // SAFETY: the window is stored in the same struct and dropped after the renderer
        let mut renderer = unsafe { Renderer::new_unchecked(&window, width, height) }
            .expect("Cannot initialise the GPU renderer");
        // The emulator is paced by its audio output: waiting for VSync as well would drift
        renderer.set_vsync(false);

        Screen {
            renderer,
            window,
            pixels: vec![0; (SCREEN_WIDTH * SCREEN_HEIGHT) as usize],
            palette: Palette::new(&PALETTE).unwrap(),
        }
    }

    /// Start the Screen component
    pub fn start(&mut self) {
        self.pixels.fill(0x0f); // Black
        self.present();
    }

    pub fn update_pixel(&mut self, x: u8, y: u8, color: u8) {
        let address = x as usize + y as usize * SCREEN_WIDTH as usize;
        // Palette RAM entries are 6 bits wide
        self.pixels[address] = color & 0x3f;
    }

    /// Display the current picture
    pub fn present(&mut self) {
        let frame = Frame::new(SCREEN_WIDTH, SCREEN_HEIGHT, &self.pixels, &self.palette)
            .expect("The NES picture has a fixed size");
        if let Err(err) = self.renderer.render(&frame) {
            error!("Cannot display the picture: {}", err);
        }
    }

    /// To call when the window is resized: uses its size in pixels (HiDPI screens)
    pub fn resize(&mut self) {
        let (width, height) = self.window.drawable_size();
        self.renderer.resize(width, height);
    }

    /// Scaling mode (fit with black bars by default, integer factor, fill, stretch)
    #[allow(dead_code)]
    pub fn set_scaling_mode(&mut self, mode: retro_render::ScalingMode) {
        self.renderer.set_scaling_mode(mode);
    }
}

/// NES color palette
const PALETTE: [[u8; 3]; 64] = [
    [84, 84, 84],
    [0, 30, 116],
    [8, 16, 144],
    [48, 0, 136],
    [68, 0, 100],
    [92, 0, 48],
    [84, 4, 0],
    [60, 24, 0],
    [32, 42, 0],
    [8, 58, 0],
    [0, 64, 0],
    [0, 60, 0],
    [0, 50, 60],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [152, 150, 152],
    [8, 76, 196],
    [48, 50, 236],
    [92, 30, 228],
    [136, 20, 176],
    [160, 20, 100],
    [152, 34, 32],
    [120, 60, 0],
    [84, 90, 0],
    [40, 114, 0],
    [8, 124, 0],
    [0, 118, 40],
    [0, 102, 120],
    [0, 0, 0],
    [0, 0, 0],
    [0, 0, 0],
    [236, 238, 236],
    [76, 154, 236],
    [120, 124, 236],
    [176, 98, 236],
    [228, 84, 236],
    [236, 88, 180],
    [236, 106, 100],
    [212, 136, 32],
    [160, 170, 0],
    [116, 196, 0],
    [76, 208, 32],
    [56, 204, 108],
    [56, 180, 204],
    [60, 60, 60],
    [0, 0, 0],
    [0, 0, 0],
    [236, 238, 236],
    [168, 204, 236],
    [188, 188, 236],
    [212, 178, 236],
    [236, 174, 236],
    [236, 174, 212],
    [236, 180, 176],
    [228, 196, 144],
    [204, 210, 120],
    [180, 222, 120],
    [168, 226, 144],
    [152, 226, 180],
    [160, 214, 228],
    [160, 162, 160],
    [0, 0, 0],
    [0, 0, 0],
];
