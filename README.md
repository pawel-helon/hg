# HG

Mobile-first Leptos prototype with local sample challenges, games, and player rankings.

## Development

Install stable Rust, add the browser target with `rustup target add wasm32-unknown-unknown`, and install Trunk. Run `trunk serve --open` from the repository root.

## Production

Build the static site with `trunk build --release --dist target/site`. The output contains the HTML, JavaScript, WebAssembly, CSS, and local assets. Serve it over HTTP.

To publish a new build from a linked Vercel CLI workspace, run `npx vercel deploy target/site --prod`. Verify the project and account when linking a new workspace.

## Credits

Adapted Rust/UI components are under `src/ui` with their MIT license. Inter and Poppins licenses are in `assets/fonts`.
