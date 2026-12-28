use leptos::prelude::*;

const GREETING: &str = "Hello, World!";
/// ASCII space. XOR-ing a letter with it flips its case.
const MASK: u8 = 0x20;

/// Printable stand-in for a byte: space is an open box, control codes use
/// Unicode "control pictures".
fn glyph(byte: u8) -> char {
    match byte {
        b' ' => '\u{2423}',
        0..0x20 => char::from_u32(0x2400 + u32::from(byte)).unwrap_or('?'),
        _ => char::from(byte),
    }
}

/// Interactive hero piece: press a byte to XOR it with 0x20.
#[component]
pub fn XorStrip() -> impl IntoView {
    let bytes = RwSignal::new(GREETING.as_bytes().to_vec());
    let selected = RwSignal::new(0usize);
    let current = move || bytes.with(|b| b[selected.get()]);

    let flip_all = move |_| bytes.update(|b| b.iter_mut().for_each(|c| *c ^= MASK));

    let tile = move |i: usize| {
        let byte = move || bytes.with(|b| b[i]);
        view! {
            <button
                type="button"
                class="byte"
                class:byte-on=move || selected.get() == i
                aria-label=move || format!("XOR byte 0x{:02X} with 0x20", byte())
                on:click=move |_| {
                    selected.set(i);
                    bytes.update(|b| b[i] ^= MASK);
                }
            >
                {move || glyph(byte())}
            </button>
        }
    };

    // Keep each word together when the strip wraps on narrow screens.
    let mut start = 0;
    let words = GREETING
        .split_inclusive(' ')
        .map(|word| {
            let range = start..start + word.len();
            start = range.end;
            view! { <div class="flex gap-1">{range.map(tile).collect::<Vec<_>>()}</div> }
        })
        .collect::<Vec<_>>();

    view! {
        <div class="xor">
            <div class="flex flex-wrap gap-1">{words}</div>

            <div class="mt-6 grid grid-cols-8 gap-1" aria-hidden="true">
                {(0..8u8)
                    .rev()
                    .map(|bit| view! {
                        <span class="bit" class:bit-mask=(1u8 << bit) == MASK>
                            {move || (current() >> bit) & 1}
                        </span>
                    })
                    .collect::<Vec<_>>()}
            </div>
            <p class="mt-3 text-sm text-muted" aria-live="polite">
                {move || format!("Selected byte: 0x{:02X}. The cyan bit is the one 0x20 flips.", current())}
            </p>

            <div class="mt-5 flex flex-wrap items-center justify-between gap-3">
                <p class="text-sm text-muted">"Press a byte to XOR it. Press again to undo."</p>
                <button type="button" class="btn" on:click=flip_all>"Flip all"</button>
            </div>
        </div>
    }
}
