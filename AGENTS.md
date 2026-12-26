# Instructions for coding agents

This repository makes one **drawing function** for the app sss-zine.
A drawing function is a plugin written in Rust. It takes a few values from the user of the app and returns a figure as an SVG text.
You help the developer of this repository to write it.

## How the repository starts

A new drawing function starts as a clone of the template, not from a fork.
A clone shares its history with the template, so later updates of the template merge cleanly.

When the developer asks you to start a new drawing function, give them these steps. `<name>` is the name of the drawing function, and `<url>` is the URL of their new repository.

```
git clone https://github.com/sosuisen/drawing-function-template.git <name>
cd <name>
git remote rename origin template
git remote add origin <url>
```

Then, before the first push, change `namespace = "sosuisen"` in `src/lib.rs` to the owner of their repository, in lower case, and commit it. The checks on GitHub fail with the namespace of the sample.

```
git commit -am "chore: set the namespace"
git push -u origin main
```

- The new repository must be empty: no README, no `.gitignore`, no license, so it has no commits.
- Do not push unless the developer asks.
- Run `git remote -v` when you are not sure. In a repository that started in this way, `template` is the template and `origin` is the repository of the developer.

## Before you write code

1. Read `docs/rules.md` from start to end. It is the specification. Everything that the app refuses is in it. A Japanese copy is in `docs/rules.ja.md`.
2. Read `src/lib.rs`. It is a working sample, a star. It shows the shape of the code.
3. Ask the developer these questions, and wait for the answers. Do not guess.
   - **What figure do you want to draw?** Ask for a description, or for a sketch or an example picture.
   - **Which values should the user of the app be able to change?** For each value, ask for its meaning, its type, its smallest and largest value, and its default.
   - **Is there anything random in the figure?** If yes, it needs a seed field.
   - **Are there values that do not work together?** These become validation errors.
   - **What are the name and the description that the user of the app reads, in English and in Japanese?**
   - **What are the labels and the error messages in English and in Japanese?** The app shows them in its own language. Offer a translation when the developer gives only one language.
   - **What is the package name?** It is the `name` of `[package]` in `Cargo.toml`, and a part of the name of the plugin file. Ask also for the authors and the license of `[package]`.
   - **Who is the owner of the GitHub repository of the plugin?** It is the account name or the organization name. Write it in lower case as `namespace` in `src/lib.rs`. The sample has `sosuisen`. The plugin file is `dist/<namespace>.<name>.wasm`.
   - **How should the figure change with the size of its frame?** Ask about a wide, a tall, a small and a large frame. The app stretches the picture to the frame and does not keep its ratio. With `draw_in_frame`, the function can draw for the frame. For example, a circle stays round, or a line keeps its width.
4. Tell the developer the fields that you plan, as a table: label, type, range and default. Start to write code after the developer agrees.

When the developer speaks another language than English, ask and answer in that language.

## How to map the answers to fields

| The value is | Use | Notes |
| --- | --- | --- |
| a count, a whole number | `i32` | with `min`, `max`, `default` |
| a size, a ratio, an angle | `f64` | with `min`, `max`, `default` |
| one of a few named kinds | an enum with `#[derive(Choice)]` | one `#[label(en = "...", ja = "...")]` for each variant |
| a color | `Color` | 6 hex digits: red, green, blue. No opacity |
| a random look | `Seed` | make all random numbers from it |

There is no text field, no on/off field and no opacity field. For on/off, use a choice with two variants. For opacity, use a number field of your own.

## How to draw for the frame

The frame is the rectangle on the sheet that the app draws the picture in. The user changes its size with the handles.
`Draw` has two functions.

```rust
impl Draw for Star {
    fn draw(&self) -> Result<String, Invalid> {
        // no frame: choose the size and the shape yourself
    }

    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        // draw for a frame of this size
    }
}
```

- You must write `draw`. The app makes the first frame of a new figure from the `width` and the `height` of its SVG.
- `draw_in_frame` is optional. Without it, the SDK calls `draw` for every frame, and the app stretches that SVG. Write it when the answer of the developer needs it.
- Import `Frame` from `drawing_function_sdk`. `src/lib.rs` shows both functions.

`Frame` gives three numbers.

| Call | Type | What it is |
| --- | --- | --- |
| `frame.width()` | `f64` | The width of the frame, in pixels of the sheet. |
| `frame.height()` | `f64` | The height of the frame, in pixels of the sheet. |
| `frame.aspect_ratio()` | `f64` | The width divided by the height. |

The width and the height are from 1 to 16384. They may have fractions: the app passes them in steps of 0.01.

The app stretches every SVG to the frame, and it does not keep the ratio. So the size of the SVG decides what the frame does.

| You return | What happens |
| --- | --- |
| An SVG with the size of the frame | 1 in the SVG is one pixel of the sheet. A line keeps its width in every frame. |
| An SVG with the ratio of the frame | A circle stays round. The picture grows with the frame. |
| An SVG with another ratio | The app stretches it to the frame. |

The app calls the function at these times.

| When | The call |
| --- | --- |
| The user adds a figure | Two calls. First `draw`, without a frame. The app makes the frame from this SVG. Then `draw_in_frame` with the size of that frame. |
| The user changes a value | `draw_in_frame` with the size of the frame. |
| The user lets go of a resize handle | `draw_in_frame` with the new size, once, when the size differs from the size before the drag. |

The app does not call the function while the user drags a handle. It stretches the SVG that it has.

Write the checks of the values and the drawing once, and call them from both functions. `src/lib.rs` does this with `check` and `svg`.

## Rules that you must not break

These are the ones that agents break most. `docs/rules.md` has all of them.

- Write code only in `src/`. Write the README files again for the plugin, in the way that "Write the README" tells. Except in "Taking in updates of the template", do not change `tools/`, `.cargo/config.toml`, `rust-toolchain.toml`, `install.sh`, `install.ps1`, `.github/`, `docs/`, or the part of `Cargo.toml` below the line that says so.
- Try to work without a new dependency. If you need one, ask the developer first. Then add it only at the marked place under `[dependencies]` in `Cargo.toml`. It must build for `wasm32-unknown-unknown`. A plugin cannot read files, the network, the clock or the random numbers of the system.
- The same values and the same frame size must always give the same SVG. Make random numbers only from the `Seed` field.
- Never fail because of the frame size. Every width and height from 1 to 16384 must draw, also with fractions. Do not return a validation error for a frame. When the picture grows with the frame, keep the number of shapes and the length of the SVG under a fixed bound.
- Do not divide by a length that comes from the frame after you subtract from it. A frame can be 1 wide or 1 high.
- The default values must draw a figure. They must not give a validation error.
- The root `<svg>` needs `width`, `height` and `viewBox`.
- The app draws with Skia. Do not use `<text>`, a `<style>` element, markers or `<symbol>`. Write `xlink:href` on `<use>`, never a plain `href`.
- Keep the SVG small. Its length must stay under 1MiB and its **drawing amount** under 100,000. Read "The drawing amount" in `docs/rules.md` before you use `<use>`, clip paths, masks, filters, patterns, gradients or images. Draw plain paths when you can. `cargo wasm` and the preview check the drawing amount, but only for the values that they draw. When the amount grows with a value or with the frame size, think about the largest case yourself.
- Keep the work of one call small. A call that runs too long or uses more than 64MiB fails in the app. Do not write loops whose length depends on a value without a `max`.
- Do not panic. Do not use `unwrap` on a value that can fail with the values of the user.
- Do not write a coordinate that is infinite or NaN into the SVG. Check every division by a value of the user.
- Do not name the arguments struct `DrawingFunction`.
- Do not leave the `namespace` of the sample. With a namespace that is not the owner of the repository, `cargo wasm` passes on your machine and fails on GitHub Actions. When people already use the plugin, do not change the namespace.
- Take the name for `Invalid::field` from `Self::FIELD` of the arguments struct.
- Do not name your own types `Color` or `Seed`.
- When people already use the plugin, do not change the name of a field or of a choice variant, and raise `plugin_version` by 1 when you change the fields or the picture. Ask the developer whether the plugin is already in use.

## How to check your work

Run these, in this order, and fix what they report.

```
cargo fmt
cargo test
cargo wasm
```

- Write tests in `src/` for what the developer asked: the number of shapes, the validation errors, and that the same values give the same SVG.
- When you write `draw_in_frame`, test it too: a wide and a tall frame, a frame with fractions, the smallest and the largest frame, and that the same frame gives the same SVG. Make a frame in a test with `Frame::new(width, height)`. It returns `None` outside 1 to 16384.
- `cargo wasm` builds the plugin file and runs it in the same way as the app. It must pass before you say that the work is done. The first run takes a few minutes.
- `cargo wasm` also draws the default values in four frame sizes: 1×1, 16384×1, 1×16384 and 16384×16384. It fails when one of them fails.
- `cargo preview` opens a window. You cannot look at it, so ask the developer to run it and to tell you what the picture looks like. Ask them to try the smallest and the largest values. Ask them to press "Free size" and to drag the handles of the frame to a wide, a tall, a small and a large frame.
- The preview passes no frame with "Keep the ratio", so it shows the picture of `draw`. With "Free size", it passes the size of the frame, which the developer changes with its handles, so it shows the picture of `draw_in_frame`.
- `cargo wasm` changes one field at a time, and it tries the four frame sizes only with the defaults. Think about values that only fail together, and about values that fail only in a small or a large frame. Test them yourself.

## Write the README

`README.md` and `README.ja.md` of the template tell how to use the template. They do not fit the plugin.
When the code passes the checks, write both files again. They are the specification of the drawing function for the people who use it.
`README.md` is in English. `README.ja.md` is in Japanese. Both tell the same things.

Write these parts, in this order.

1. **The title.** The name of the drawing function. In `README.ja.md`, use the Japanese name.
2. **A link to the other file.** `[日本語](README.ja.md)` in `README.md`, and `[English](README.md)` in `README.ja.md`.
3. **What it draws.** Say that it is a drawing function for [sss-zine](https://github.com/sosuisen/sss-zine). Then tell in one or two sentences what the figure is.
4. **Fields.** A table with one row for each field, in the order of the arguments struct.

   | Column | What to write |
   | --- | --- |
   | Label | The label that the user of the app reads: the `en` label in `README.md`, and the `ja` label in `README.ja.md`. |
   | Field | The name of the field in the code, in backticks. |
   | Range | For a number: the smallest and the largest value. For a choice: the name of each variant in backticks. In `README.ja.md`, write the label of each variant before its name. For a color: "a color". For a seed: "a whole number". |
   | Default | The default value. For a choice: the name of the variant. For a color: the 6 hex digits. |
   | Meaning | What the value changes in the figure, and its unit. One or two short sentences. |

5. **Values that do not work together.** If the function has validation errors, list each one under the table: which values, and the message. Leave this part out when there is none.
6. **How the figure changes with the frame size.** Tell what a wide frame, a tall frame, a small frame and a large frame do to the figure. Say what stays the same, such as the width of a line or the shape of a circle, and what stretches. When the function has no `draw_in_frame`, say that the app stretches the whole figure to its frame.
7. **Build and install.** Say that Rust, installed with rustup, is needed. Then give this list of commands, with the name of your plugin file:

   ```
   cargo preview           # open a window that draws the figure
   cargo test              # run the tests
   cargo wasm              # build and check dist/<namespace>.<name>.wasm
   ./install.sh            # macOS and Linux: copy the plugin file into the app
   .\install.ps1           # Windows: copy the plugin file into the app
   ```

   In `README.ja.md`, write the comments of the commands in Japanese.
   Say that sss-zine must be started again after the file is copied.
   Link to the rules: `docs/rules.md` in `README.md`, `docs/rules.ja.md` in `README.ja.md`.
8. **License.** The license of `[package]` in `Cargo.toml`, and a link to `LICENSE`.

Take every label, name, range and default from the code. Do not write them from memory.
Do not copy the parts of the template README that tell how to use the template.
Whenever you change a field, a range, a default, a label, a validation error, or how the figure changes with the frame size, change both README files in the same step.

When you are done, tell the developer what you made, which checks passed, and what you could not check. Say that you wrote the two README files again, and ask the developer to read them. Do not run `install.sh` or `install.ps1` unless the developer asks: they copy a file into the folder of the app.

## Taking in updates of the template

Do this when the developer says "take in the template updates", or asks for a newer SDK.
The template changes when the API of drawing functions or the rules change. The most important part is the `rev` of the SDK in `Cargo.toml`.
This is the only task in which you change the files of the template. Change them only by the merge.

### 1. Prepare

1. Run `git status`. When there are changes that are not committed, stop and ask the developer.
2. Run `git remote -v`. When there is no remote `template`, add it:

   ```
   git remote add template https://github.com/sosuisen/drawing-function-template.git
   ```

3. Run `git fetch template`.
4. Look at what changed in the rules and in `Cargo.toml`. Keep it for your report.

   ```
   git diff HEAD template/main -- docs/rules.md Cargo.toml
   ```

### 2. Merge

```
git merge template/main
```

### 3. Resolve each conflict

In a merge, `--theirs` is the template and `--ours` is the repository of the developer.

| File | Whose | In a conflict |
| --- | --- | --- |
| `docs/rules.md`, `docs/rules.ja.md` | the template's | Take the version of the template. |
| `AGENTS.md` | the template's | Take the version of the template. Then write the notes of the developer again at its end, if there were some. |
| `.github/workflows/ci.yml` | the template's | Take the version of the template. |
| `tools/`, `.cargo/config.toml`, `rust-toolchain.toml` | the template's | Take the version of the template. |
| `install.sh`, `install.ps1`, `.gitignore` | the template's | Take the version of the template. |
| `src/` | the developer's | Keep the version of the developer. |
| `README.md`, `README.ja.md` | the developer's | Keep the version of the developer. |
| `LICENSE` | the developer's | Keep the version of the developer. |
| `Cargo.toml` | shared | Edit it by hand. Keep the `[package]` part of the developer and their own dependencies at the marked place. Take the rest from the template, with the three `rev` values. |
| `Cargo.lock` | cargo's | Do not merge it by hand. Take either side, and run `cargo check`. cargo writes it again. |

```
git checkout --theirs <file>    # take the version of the template
git checkout --ours <file>      # keep the version of the developer
git add <file>
```

- **Never overwrite `src/`, `README.md`, `README.ja.md` or `LICENSE` with the files of the template.** The template holds a sample, a star. The files of the developer are the real work.
- A file that is in no row of the table: ask the developer.
- For `Cargo.lock`, run `git checkout --theirs Cargo.lock`, then `cargo check`, then `git add Cargo.lock`.
- After `Cargo.toml` is resolved, check that the three `rev` values are the same as in `template/main`, and that the name of the package is still the name of the developer.
- When no conflict is left, run `git commit --no-edit`. Do not push unless the developer asks.

### 4. Check

Run the checks of the CI, in this order.

```
cargo fmt --check
cargo clippy --all-targets --features preview,wasm -- -D warnings
cargo test
cargo build --features preview --bin drawing-function-preview
cargo wasm
```

When the build, a test or `cargo wasm` fails after the update, the API changed. Read `docs/rules.md` again from start to end, and fix the drawing function in `src/`. When the fix changes the picture or the fields, follow the rule of `plugin_version`, and change both README files.

### 5. Report

Tell the developer:

- the old and the new `rev`,
- what changed in `docs/rules.md`, in a few sentences, and whether the drawing function needs a change because of it,
- which files had a conflict, and which version you took for each,
- which checks passed, and what you could not check.
