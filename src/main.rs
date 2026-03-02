/*
By: Dominik Moldrzyk
Date: 2026-02-27
Program Details: Have 3 buttons that display a nursery rhyme and a image that correlates wit the rhyme.
*/

mod modules;

use crate::modules::grid::draw_grid;
use crate::modules::label::Label;
use crate::modules::still_image::StillImage;
use crate::modules::text_button::TextButton;
use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "rust_nursery_rhymes".to_string(),
        window_width: 1024,
        window_height: 768,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    //Grid used to help put labels and buttons in the right place for planning purposes.
    draw_grid(50.0, BROWN);
    //Label to display nursery rhymes to the user.
    let mut lbl_draw = Label::new("Pick a nusery rhyme.", 50.0, 100.0, 30);
    //Image used to corelate the nursery rhyme to the user.
    lbl_draw.with_border(BLUE, 2.0);
        let mut  img_rhyme = StillImage::new(
        "",
        500.0,  // width
        500.0,  // height
        250.0,  // x position
        200.0,   // y position
        true,   // Enable stretching
        1.0,    // Normal zoom (100%)
    ).await;
    //Different buttons that are clicked and interacted with.
    let btn_exit = TextButton::new(700.0, 700.0, 50.0, 50.0, "Exit", RED, DARKPURPLE, 30);
    let btn_bridge = TextButton::new(100.0, 200.0, 100.0, 50.0, "Bridge", GREEN, DARKGREEN, 30);
    let btn_lamb = TextButton::new(100.0, 400.0, 100.0, 50.0, "Lamb", YELLOW, ORANGE, 30);
    let btn_muffin = TextButton::new(100.0, 600.0, 100.0, 50.0, "Muffin", BLUE, DARKBLUE, 30);

    loop {
        //Actions that happen every frame that the program runs through.
        clear_background(WHITE);
        draw_grid(50.0, BROWN);
        lbl_draw.draw();
        img_rhyme.draw();
        //Actions that happen when a button is clicked.
        if btn_exit.click() {
            break;
        }
        if btn_bridge.click() {
            lbl_draw.set_text("London Bridge is falling down.");
            img_rhyme.set_image("assets/london.png").await;
        }
        if btn_lamb.click() {
            lbl_draw.set_text("Mary had a little lamb.");
            img_rhyme.set_image("assets/cute-white-sheep-cartoon-701751694513943zcumbbvyjl.png").await;
        }
        if btn_muffin.click() {
            lbl_draw.set_text("Do you know the muffin man?");
            img_rhyme.set_image("assets/muffin.png").await;
        }
        next_frame().await;
    }
}
