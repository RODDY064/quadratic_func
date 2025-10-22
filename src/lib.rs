mod utils;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn quadratic(a: f64, b: f64, c: f64) ->  Vec<f64> {
    if a == 0.0 {
        panic!("x exponent 2 co-effiecient cannot be zero (0)");
    };
    let discriminant = (b as f64).powi(2) - 4.0 * (a as f64) * (c as f64);

    if discriminant < 0.0 {
        panic!("No real roots!");
    }

    let sqrt_disc = discriminant.sqrt();

    let positive = {
        let num = -(b as f64) + sqrt_disc;
        let dum = 2.0 * (a as f64);

        num/dum
    };

    let negative = {
        let num = -(b as f64) - sqrt_disc;
        let dum = 2.0 * (a as f64);

       num/ dum
    };

    vec![positive, negative]
}
