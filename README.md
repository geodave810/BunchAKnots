# Bunch-a-Knots Macramé & Weaving Designer

Design macramé, braids, flat weaves, wall hangings, net bags, baskets and Celtic mats on screen before you cut any cord. Build a piece from sections, see it in 3D from any side, watch it being made step by step, and get the cords to cut. A separate program from Bunch-a-Beads, by the same author.

![A striped basket, in a browser](docs/screenshot.png)

One project makes both versions: the program for Windows, Linux and macOS, and the web version that runs in a browser.

## Download
Ready-to-run downloads are on the [**Releases**](../../releases) page. Unzip and run; there is nothing to install.
- **Windows:** the program isn't signed, so Windows may say "Windows protected your PC". Click **More info > Run anyway**.
- **macOS:** for Apple Silicon Macs (M1 and newer). It isn't signed by Apple, so the first time, right-click it and choose **Open**, or allow it under **System Settings > Privacy & Security**.
- **Linux:** for recent Ubuntu, Mint, Debian and similar. Run `chmod +x BunchAKnots` if it won't start.
- **Web:** `BunchAKnots-web-(version).zip` is for putting on a web site. See **Web version** below.

## Build and run
You already have everything if you build Bunch-a-Beads (Rust, plus Microsoft's C++ build tools on Windows).

```powershell
cd C:\dev\BunchAKnots
cargo run --release     # the program: target\release\BunchAKnots.exe
cargo test              # the tests
```

The first build downloads its libraries and takes several minutes. Versions are pinned in `Cargo.lock`.

## Using it
1. Pick a type and then a design from **Patterns**, or **File > New**.
2. **Cords** (left): how many, their colors, thickness and kind, and whether they start loose or folded over a dowel.
3. **Sections** (right): press **+ Add a section**, pick a type and then the weave, knot or beads. They're worked from the top down. The bar beside the picture shows which section is chosen.
4. Drag the picture to turn it, use the wheel to zoom, and drag with the right button to move it.
5. **Show Me How** shows one section being made. **Watch it being made** shows the whole piece.
6. The **cut list** and **steps** follow every change. **Make the piece ... long** repeats the chosen section until the length is as close as it can get.
7. **Help** explains all this in the program, with a line on each weave and knot.

| Weaving and braids | Macramé knots | Beads and finishing |
|---|---|---|
| Flat braid, 3 cords or more | Square knots | Beads |
| Round braid, 4 to 16 cords | Half-knot spiral | Button |
| Flat weave | Alternating square knots | Overhand knot |
| Twill weave | Lark's head chain | Sliding knot closure |
| Basket weave | Half-hitch bars, straight or slanting | Wrapped bundle |
| Herringbone weave | | Loose cords, fringe |
| Diamond weave | | |

**Celtic mats:** a **Celtic mat** is flat, for a coaster or a table mat. A **Turk's head** is a ring, as a flat coaster or a bracelet. Both are one cord going over and under itself, laid once or up to 6 times side by side. Only sizes that one cord can fill are offered, so the size buttons skip some numbers. A mat is a whole piece in itself, so it starts a new design. The steps give the order of overs and unders for laying the first cord.

**Wall hangings:** hang the cords from a dowel, then add rows of separate yarn. **Woven yarn** goes over and under in one color, or with a triangle, diamond or slope in a second color, or as any picture you like (**Shape > My own picture**): paint it on a grid, one box for each cord of each row, in up to 8 colors. **Soumak braid** wraps the yarn into a raised line, and two rows look like a braid. **Knotted fringe** is short pieces tied on in rows and trimmed straight, slanting or to a point. They mix with any of the macramé knots. The yarn is drawn as thick as the cords, and the cut list adds it up by color.

**Make a Pattern** (in the Patterns menu) makes wall hangings from a theme: seasons, holidays, nature, the coast, and geometric styles such as Southwestern, stained glass and Art Deco. It shows six at a time. Choose what's in it, the layout, colors, rows, symmetry, density, detail and border, or ask for six more. Each has a number, and the same number and choices always make the same pattern. The pattern is an ordinary design, so you can paint on it afterwards. Fifty ready-made ones are in the same menu under **Seasons**, **Holidays**, **Nature**, **Coastal** and **Geometric**. All of them fit the 24-cord loom.

**Build Your Own Theme** (in the Patterns menu, or **Build Your Own** under **Kind** in Make a Pattern) mixes any of the 42 pictures, up to 12 at once. For each one, choose how often it comes up and its main color, or leave the color to the program. Then choose the layout, a background (hills, mountains, sea, a banded sky, stripes, checks or zigzags), what's around the pictures (sun, moon, gulls or dots), the picture size, and a border and its style. Starting from another theme in Make a Pattern keeps its pictures and colors. Some pictures need 16 of the 24 cords, such as the fox and the owl, so they mostly appear alone.

**My Themes:** in Make a Pattern, **Save as My Theme** keeps all the choices under a name of your own: what's in it, the layout, colors, rows, symmetry, density, detail and border. It's then in the **Kind** list and under **Patterns > My Themes**, and **Make 6 More** works as with any theme. **Save to a File** makes a small `.knottheme` file to send to someone or to keep. The program keeps themes in `my-themes.txt`, in `%APPDATA%\BunchAKnots` on Windows and `~/.config/BunchAKnots` on Mac and Linux. The web version keeps them in the browser, which can lose them, so save the ones you want to keep to files.

**Change Colors** (in the Edit menu) gives any design other colors without changing the pattern. Change them one at a time, or take a theme's colors. It warns when two are hard to tell apart.

**Net bags:** a net worked in the round with square knots, from two ring handles (**Starts > On two ring handles**) or one hanging ring. It needs 16, 24, 32, 40 or 48 cords. Set the width lying flat, the height and the rows of net. The notes say how big the holes are.

**Woven baskets:** worked from the base up, with stiff round reed or cane. **Basket base** crosses the spokes and twines round them until it's the size you set, and sets how far the sides lean out. Then add rows of **Woven sides** (over one, under one) or **Twined sides**, each with two weavers in any colors, and a **Folded border** to lock the rim. A basket needs 16, 24, 32, 40 or 48 side stakes, and takes only basket sections. The weavers' colors are at the top of **Cords**: change one there and it changes everywhere, or choose a section to change just that band.

**Coiled rope baskets:** one rope coiled from the middle, each turn sewn to the last. Set the base, the height and how far the sides lean out. Up to 6 colors of rope follow each other from the middle to the rim. The notes say how much thread it takes.

**Friendship patterns:** pick chevrons, stripes, zigzag or diamonds, or paint your own on the grid, one dot for each knot. The program chooses the cord colors, their order and which knot goes where, and writes a knot chart (F, B, FB and BF). Not every picture can be tied: knots that can't get their color are marked with a cross.

**Plant hangers:** add a **Pot hanger** section (it needs 12, 16, 20 or 24 cords, 4 to an arm). Set the pot's size, the knots on each arm and the rows in the net. In an empty design it adds the whole hanger, from the ring to the tassel. Two pot hanger sections make a double one.

**Bead photos:** choose a **Beads** section and press the button beside **Look**. 54 stone beads from Bunch-a-Beads are built in, or use a picture of your own (PNG or JPEG, with the bead's hole from side to side; a clear background is best). Your own pictures are saved in the design file, but left out of share links.

**Design sheet:** **File > Design Sheet to Print** makes a PDF with the picture as it's turned on the screen, the cut list, the steps and the knot charts in color. It's US Letter for inches and A4 for centimeters.

**Two-color weaving:** any weave can use one weaving cord (the left outside one) or two (both outside ones), for stripes across, stripes along, or checks.

**Starts:** loose ends, a loop for a button or bead, folded over a dowel, or through a hanging ring. With a loop, the finished length is measured from the loop to the button.

## Web version
The same program runs in a web browser, with no install. Designs are saved as downloads, and the browser remembers the last design between visits. On a phone, the picture, sections and cords are on separate tabs.

**Share links:** **File > Share as a Link** packs the whole design into a web address to send to someone. Nothing is stored on the server. Opening a link doesn't lose the visitor's own design: it's under **File > My Design From Before the Link**. The desktop program opens links too, with **File > Open a Share Link**.

**Put it on a web site:** make a new folder on the site, for example `knot-designer`, and copy everything from the `BunchAKnots-web-(version).zip` into it, including `.htaccess`. Then link to it: `<a href="knot-designer/">Try Bunch-a-Knots in your browser</a>`. If the page stays on "Loading...", the server isn't sending `.wasm` files as `application/wasm`; the `.htaccess` fixes that on Apache servers.

**Build it again after a change:** double-click `build_web.bat`. It works like the one in Bunch-a-Beads and makes a new `BunchAKnots-web-(version).zip` in the project folder. GitHub makes the same zip for every release. When updating the site, delete the old files in that folder first, because their names change with each build. To change the bar, links or wording round the program, edit `knots-app/index.html`.

**Loom machine:** **File > Save for Loom** turns a hanging into passes for a 24-cord loom with 4 yarn arms, stopping for a yarn change if there are more colors, and shows the front and back a pass at a time. It gives the time and the yarn for each color, warns about loose yarn, and saves the passes as JSON or the machine's moves as G-code. The machine's distances, speeds and commands are settings. Nothing has been woven with it yet. The files are described in [docs/LOOM-FILE.md](docs/LOOM-FILE.md).

## About the cord lengths
Lengths are measured along the 3D model after the knots are pulled snug, plus the spare cord and loose ends you set. They have not been checked against tied pieces. Tie a short test piece first, compare, and put the difference in **My tying adjustment**.

**Version number:** change `version` in the main `Cargo.toml`. The window title, the web page and the download names all follow it.

## How the code fits together
```
knots-core/   no GUI and no dependencies, like beads-core
  design.rs   cords and sections, ready-made patterns, saving and opening (plain text .knots files)
  build.rs    follows every cord through every section, and records the steps
  mat.rs      the path of the cord in a Celtic mat or a Turk's head
  friendship.rs works out the knots for a friendship picture
  generate.rs patterns for wall hangings, from a theme and a number
  generate/own.rs  themes that people build themselves
  motif.rs    the little pictures they're made with
  mytheme.rs  people's own themes, and their file
  recolor.rs  other colors for a finished design
  loom.rs     a hanging as passes for the loom machine
  machine.rs  the loom's own settings, its times and its G-code
  relax.rs    pulls the cords snug without letting them pass through each other
  render.rs   draws the cords with a depth for every pixel, and the cord's own twist
  report.rs   cut list, beads and written steps
  pdf.rs      the printed design sheet
  gif.rs      the GIF writer, from Bunch-a-Beads
knots-app/    the window (egui / eframe), desktop and web
  app.rs      everything you see
  platform.rs files and background work: desktop vs web
  link.rs     share links
  help.rs     the Help and About boxes
  color_box.rs the Change Colors box
  library.rs  bead photos (listed in beads.rs, pictures in the beads folder)
  index.html  the web page round the program (built with Trunk)
tools/        notices.py writes THIRD-PARTY-NOTICES.txt
```

**Adding a knot:** add it to `Kind` in `design.rs`, give its cords their path in `Builder::section` in `build.rs`, and its wording in `report.rs`. The 3D view, animation, cut list and GIF then work by themselves. The tests check that cords don't run into each other and that pulling a knot snug never changes how it's tied.

`cargo run --release -p knots-core --example sheet -- somefolder` draws every knot, front and back.

## Publishing on GitHub
The settings are in `.github/workflows`:
- **`build.yml`:** every time you push, GitHub builds and tests the program on Windows, Linux and macOS, and checks that the web version still compiles. When you push a version tag, it also makes a **Release** with a download for each system.
- **`web.yml`:** on a version tag, builds the web version and adds its zip to the Release. It also publishes it on GitHub Pages, if you turn that on.

**Publishing a version**, with [GitHub Desktop](https://desktop.github.com):
1. Change `version` in `Cargo.toml` and build once, so that `Cargo.lock` follows.
2. Type a short summary and click **Commit to main**.
3. In **History**, right-click the top entry, choose **Create Tag…**, and type the version with a `v` in front, such as `v0.15.0`.
4. Click **Push origin**.

When the **Actions** tab on GitHub is green, the **Releases** page has:
   - `BunchAKnots-windows-0.15.0.zip`
   - `BunchAKnots-linux-0.15.0.tar.gz`
   - `BunchAKnots-macos-0.15.0.tar.gz`
   - `BunchAKnots-web-0.15.0.zip`

If the tag and the version in `Cargo.toml` don't match, the build stops and says so.

**A web page on GitHub (optional):** in the repository's **Settings > Pages**, set **Source** to **GitHub Actions**. Then open **Actions > Web version > Run workflow**. The page is at `https://<your-name>.github.io/BunchAKnots/`. Until Pages is turned on, the *deploy* step shows as failed, but the zip is still made.

## Support This Project ☕
This project is released as open source and free to use.

If you find it useful and would like to support future improvements, you can **buy me a coffee:** <https://buymeacoffee.com/geodave>

Support is entirely optional, but always appreciated.

## License
The program is under the MIT License, see `LICENSE`. Copyright (c) 2013-2027 David Bunch.

**Photographs:** Copyright © 2013–2027 David Bunch. All rights reserved for original photographs and other personally created assets. This covers the stone bead photographs in `knots-app/beads`, which are not under the MIT License. It doesn't limit what you may do with the patterns, below.

**Your patterns:** Patterns generated by Bunch-a-Knots are available for personal and commercial use. You may weave, reproduce, and sell finished products made using these patterns. No royalty or attribution is required for use of the generated patterns.

**Other people's work:** the libraries, fonts and other parts that the program is built with are listed in `THIRD-PARTY-NOTICES.txt`, with their licenses. The file is in every download, and the program shows it from **Help > About**. After changing a dependency, write it again with `python tools/notices.py`; the tests fail if it has fallen behind `Cargo.lock`.
