# Module 10 Tutorial - YewChat 💬

Julius Albert Wirayuda  
2406425792

> Source code from [Let’s Build a Websocket Chat Project With Rust and Yew 0.19 🦀](https://fsjohnny.medium.com/lets-build-a-websockets-project-with-rust-and-yew-0-19-60720367399f)

## Installation

1. Install the required toolchain dependencies:

   ```bash
   npm i
   ```

2. Run the program:

   ```bash
   npm start
   ```

## 3.1. Original Code

![Original](images/3.1.png)

## 3.2. Add some creativities to the webclient

![Creative](images/3.2.png)

Implemented a modern, highly interactive **"Glassmorphic Nebula"** visual overhaul featuring translucent animated panels, subtle blur backdrops, pulse status indicators, and sleek custom fonts (*Outfit*). To enhance usability and prevent connection dropping, the profile management system was refactored from a separate route into an in-page, state-persistent modal panel. We also introduced 10 creative slash commands (such as `/dance` for GIFs and various text emojis) and implemented rigorous performance optimizations: caching global states, switching to non-allocating static slices/slices, adding safe JSON error handling, and configuring WASM release compilation flags; to ensure a fast, robust, and delightful SPA experience.
