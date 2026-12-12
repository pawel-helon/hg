# HG

Mobile-first Leptos prototype with local sample challenges, games, and player rankings.

## Development

Install stable Rust, add the browser target with `rustup target add wasm32-unknown-unknown`, and install Trunk. Run `trunk serve --open` from the repository root.

## Production

Build the static site with `trunk build --release --dist target/site`. The output contains the HTML, JavaScript, WebAssembly, CSS, and local assets. Serve it over HTTP.

For Vercel, use the repository root as the project root. `vercel.json` selects the Other preset and runs `scripts/vercel-build.sh` to build the static site into `dist/`. The app needs no environment variables.

## Credits

Adapted Rust/UI components are under `src/ui` with their MIT license. Inter and Poppins licenses are in `assets/fonts`.
