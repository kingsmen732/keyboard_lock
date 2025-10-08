# KeyBoard_Locker

KeyBoard_Locker is a utility for temporarily locking your laptop keyboard—ideal for cleaning or relaxing with pets without accidental key presses. Inspired by the macOS keyboard lock feature.

## Features

- Lock and unlock your keyboard with a simple triple-tap shortcut.
- Prevent unintended input while cleaning or playing with pets.
- Lightweight and easy to use.

## Getting Started

### Build Instructions

To build the project, use [Cargo](https://doc.rust-lang.org/cargo/):

```sh
# Build in debug mode (unoptimized)
cargo build

# Build in release mode (optimized)
cargo build --release
```

The compiled binary will be located in the `target/debug` or `target/release` directory.

### Running

After building, run the executable from your terminal:

```sh
./target/release/keyboard_locker.exe
```

## Creating a New Release

To tag and push a new release using Git:

```sh
git tag v1.0.0
git push origin v1.0.0
```

Replace `v1.0.0` with your desired version number.

## Contributing

Contributions are welcome! Feel free to open issues or submit pull requests.

## License

This project is licensed under the MIT License.
