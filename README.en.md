<!--
  English version of README.md (the Japanese README is the master).
  When README.md changes, change this file in the same commit. The places that hold version numbers, the exe size and
  startup times are listed in docs/release-v7.md, section 2.
  Wording of buttons and messages follows the English window (tr("Japanese", "English") in rs/) and dev/make_manual_en.py.
  The notebook version is in Japanese only, so it is only outlined here.
-->
# zahyou

[日本語](README.md) | **English**

From a photo of the stars, zahyou works out **where your telescope is pointing right now** and tells you
**which way, and how far, to move it** to reach your target.

There is no need to compare the photo with a star chart and guess "that is probably this star".
Just move the hand controller the way the arrow points.
It also works in the mountains with no internet.

| | |
|---|---|
| Input | FITS / FIT / JPEG / PNG / TIFF (color images, single video frames and **star charts with black stars on white** are fine too) |
| Output | The image in its original orientation + the image with north up + the offset in right ascension and in declination |
| Field of view | 4′ to 2000′ (down to 2′ if you add more index files) |
| Analysis time | **0.1 to 0.4 seconds** offline (real images of 0.5 to 4 megapixels), about 1.1 seconds for 24 megapixels (measured with a development exe of v7 on a Core Ultra 7 265K; see "Measurements" below. v8 and later are faster) |
| Size | A single `zahyou.exe` of about 14 MB. Neither WSL nor Python is needed |

For the full description, see the
**[Installation and User Guide v4 (PDF)](zahyou-manual-v4-en.pdf)** (desktop app only).

The window can be switched between English and Japanese. It starts in Japanese the first time:
choose **English** in the drop-down (日本語) near the lower right corner, just to the left of the button with the moon icon.
Apart from this README and the user guide, the documents linked below are in Japanese.

> **From v13, the window can be switched to English.**
> - Choose "日本語" or "English" in the drop-down to the left of the dark/light button in the bottom bar. The text changes at once, and the app opens in the same language next time (the default is Japanese).
> - The English user guide (`zahyou-manual-v4-en.pdf`, desktop app only) was added to Releases. The notebook version is still in Japanese only.
> - The way images are solved and the answers are the same as in v12.

> **From v12, catalog numbers and proper names of stars can be looked up without internet.**
> - "Crossmatch table (Gaia DR4, optional)" was added to the **[Setup]** tab. Once you install it with **Download the crossmatch table** (about 2.1 GB),
>   star positions can be looked up from HIP, TYC, UCAC4, SAO, XZ and ZC catalog numbers without going online (in under 1 ms; before, a name took about 1.8 seconds the first time).
>   The forms used in Occult's lunar occultation predictions also work (`R1234` = ZC, `S98765` = SAO, `X12345` = XZ).
>   Positions come from Gaia DR4 (epoch J2017.5), from Gaia DR3 if the star is not there, and from the original catalog for stars not in Gaia. Everything works as before without the table ([see below](#crossmatch-table-optional)).
> - Other names (such as HD) are still looked up online. If you have the crossmatch table, the position is then refined with its Gaia stars down to about G 16 mag.
> - The target can be given by a proper name approved by the IAU (675 names, such as `Sirius` and `Vega`). Differences in spelling (upper and lower case, full-width characters,
>   diacritics and so on) are ignored. With neither the crossmatch table nor the internet, the coordinates in the built-in list (J2000) are used.
> - When VizieR at the CDS (Strasbourg) cannot be reached, zahyou switches to the mirror at Harvard.
> - Only the VizieR switch was added to the notebook version (it does not support the crossmatch table or proper names yet).
> - The way images are solved and the answers are the same as in v11.

<details>
<summary><b>What changed in v7 to v11</b></summary>

> **v11 solves more long exposures taken without dark-frame correction.**
> - In long color exposures without dark-frame correction, Bayer interpolation spreads hot pixels into crosses or 3×3 blocks. Hundreds of them were detected as brighter than the stars, and such images sometimes could not be solved.
> - Before solving, zahyou now applies a 3×3 median filter to the image and detects the stars again. If the filter replaces many of the bright stars
>   (which suggests that hot pixels and the like were detected as stars), the stars of the filtered image are tried first.
>   Of 271 real images of the author's that v10 could not solve, 11 can now be solved, with no wrong answers.
> - If the image still cannot be solved, the log says "Not solved even with the median-filtered image. Try an image with dark-frame correction."
> - In exchange, the filtered stars are sometimes tried first even for images that are easy to solve (for example with small star images: 37 of the 570 images that v10 could solve).
>   The answers were the same as in v10 or within 12 pixels of them (we checked that both are correct), but the slowest 3 images took 26 to 32 seconds (0.1 to 1.3 seconds in v10).
> - Solving offline takes slightly longer because of the filtering and the second detection (about 0.03 seconds for 2 megapixels and about 0.3 seconds for 24 megapixels with the exe).
> - The notebook version was changed in the same way. Everything else about solving is the same as in v10.

> **v10 fixed how zahyou recognizes images with black stars on a white background.**
> - A single pixel much darker than the rest could make zahyou take a photo of stars for "black stars on white (a star chart or a negative)".
>   It then inverted the image, detected noise as stars and could give a wrong answer (for a Hubble Space Telescope image, a place about 100° away).
>   Up to 9 isolated, extremely dark pixels (1 for images with a Bayer pattern) are now left out of this decision.
>   The notebook version was fixed in the same way.
> - In exchange, images with only 9 or fewer isolated black pixels on white are no longer treated as black stars on white
>   (v9 did not treat them so either if those pixels were absent). Stars drawn on a star chart are several pixels wide, so charts with few stars work as before.
> - Everything else about solving, and the answers, are the same as in v9.

> **v9 changed the Japanese wording of the window and the log to commonly used terms.**
> - **The notebook version can now use the same Rust solver as the exe** (the `zahyou-native` package, installed with the second pip line of cell A.
>   It also works without it. [See below](#notebook-version-for-reading-or-modifying-the-code)).
> - The way the exe solves images and the answers are the same as in v8.

> **v8 is faster and less likely to give a wrong answer.**
> - **It is faster** (where it was sped up, it gives the same answer as v7 as long as the same candidates are tried). For a 24-megapixel image, the whole process except matching (from loading to the figures)
>   went from 0.95 to 0.73 seconds, and matching in hard cases became 1.5 to 1.6 times faster. Peak memory use also went down.
> - **Wrong solutions that match only a few stars are less likely.** After 100,000 candidates have been tried, the criteria for accepting an answer become stricter.
>   The answers for the 155 images used for comparison (including 64 real images with known answers) did not change. However, for images with few stars and some false ones,
>   a weak answer that v7 just managed to find may not be accepted (in images made for this test, 2 of the 13 that v7 solved after more than 100,000 candidates).
>   In that case, the number of candidates that were not accepted and their values are shown at the end of the log line saying that the image was not solved.
> - Versions are now named with whole numbers, such as v7 and v8 (the window title is `zahyou v8 — …`).
>
> How this was measured, and the price paid for it, are described in sections 13 and 14 of [docs/rust-port.md](docs/rust-port.md) (section 14.7 has the current values).

> **From v7, offline analysis uses zahyou's own built-in engine.**
> Up to v6, zahyou handed the work to astrometry.net installed in Linux inside Windows (WSL).
> **From v7, neither WSL nor the astrometry.net programs are needed.** The index files are the same as before, in the same place (`C:\AstrometryData`).
> The program was also rewritten in Rust: the exe went from 102 MB to about 14 MB, and startup from about 4 seconds to under 1 second.
> How it works is described in [docs/design-native-solver.md](docs/design-native-solver.md) and [docs/rust-port.md](docs/rust-port.md).

</details>

> **If you use v6 to v12:** press **Check for updates** and then **Update** on the **[Help]** tab to switch to v13.
> Your settings, remembered coordinates and index files can be used as they are. If you come from v6, astrometry.net in WSL is no longer needed
> ([updating from v7 to v12](#updating-from-v7-to-v12), [updating from v6](#updating-from-v6)).

---

# ▶ Start here — the desktop app (exe)

**[Just download `zahyou.exe` from Releases and double-click it.](https://github.com/Akashi3060/zahyou/releases/latest)**
Neither Python nor VS Code is needed. There is nothing to install; it is a single file.

<details>
<summary><b>Files attached to Releases (latest version)</b></summary>

| File | Contents |
|---|---|
| `zahyou.exe` | **This is all you need** (desktop app) |
| `zahyou_v13.ipynb` and `zahyou_engine.py` | Notebook version, in Japanese ([see below](#notebook-version-for-reading-or-modifying-the-code); put both in the same folder) |
| `zahyou-manual-v4.pdf` | Installation and User Guide v4 in Japanese |
| `zahyou-manual-v4-en.pdf` | Installation and User Guide v4 in English (desktop app only) |
| `LICENSE.txt` | License of zahyou (MIT) |
| `THIRD-PARTY-NOTICES.md` | List of the libraries in `zahyou.exe` and their licenses (also shown on the [Help] tab of the exe) |
| `zahyou_native-13.0.0-cp39-abi3-*.whl` (4 files) | Package that lets the notebook version use the Rust solver (for Windows, Mac and Linux; the second pip line of cell A installs it from here) |
| `SHA256SUMS.txt` | SHA256 of all the files above (for checking that a file is genuine) |

</details>

1. Double-click `zahyou.exe` (the window appears in about a second)
2. On the **[Analyze]** tab, press **Browse...** and choose an image (you can also drag it onto the window)
3. Enter the name of the target (for example `UCAC4 660-021020` or `Vega`), or its right ascension and declination
4. Press **Run analysis**

If you have internet, this is all you need (an API key for online analysis is already built in).
To use zahyou where there is no internet, download the index files on the [Setup] tab beforehand (described below).
**However, Windows will stop you a few times when you download it for the first time.** The next section goes through the warnings one by one.

## ⚠ Windows will stop you a few times during the download (this is normal)

zahyou **is not signed by a publisher (it has no code-signing certificate)**. Certificates cost money every year,
and software distributed by individuals often has none.

Windows treats a file that is "not yet widely downloaded" as unfamiliar, so
**you can be stopped up to 4 times between downloading and starting it**. It does not mean that anyone
looked at the contents and judged them dangerous. Here is how to get past each warning.
(**On the PC where the program was made, none of these appear.**)

The screenshots below were taken on Japanese Windows with Microsoft Edge. On English Windows the wording is in English,
and it can differ a little between versions of Edge.

### 1. The browser asks what to do with zahyou.exe → Save

<img src="docs/img/dl-1-save.png" width="560" alt="The download list asks what to do with zahyou.exe and shows three buttons: Open, Save as and Save. Save, at the right end, is marked with a red frame (Japanese Windows)">

### 2. "zahyou.exe isn't commonly downloaded" → … → Keep

<img src="docs/img/dl-2-keep.png" width="620" alt="A warning with a shield icon says that zahyou.exe is not commonly downloaded. The … button at the right end of the line and the item for keeping the file in the opened menu are marked with red frames (Japanese Windows)">

Press **…** (more actions) to the right of the trash can, and choose **Keep** from the menu.

### 3. "Make sure you trust zahyou.exe before you open it" → the arrow next to Delete → Keep

<img src="docs/img/dl-3-trust.png" width="480" alt="A dialog asks you to make sure that you trust zahyou.exe before opening it. The down arrow of the Delete button at the lower right and the item for keeping the file that it opens are marked with red frames (Japanese Windows)">

**Keep is hidden inside the Delete button.** Press the **down arrow** to the right of Delete to show it.
Only after this is the file really kept. Some versions of Edge ask once more; choose **Keep anyway**.

> **If you cannot find `zahyou.exe`, you are stuck here.**
> The folder should hold a half-finished file with a name like `Unconfirmed 841468.crdownload`.
> Download it again and press through the three warnings above.

### 4. Download complete → Open file

<img src="docs/img/dl-4-open.png" width="560" alt="The download list shows zahyou.exe and a link for opening the file, which is marked with a red frame (Japanese Windows)">

### 5. The blue "Windows protected your PC" → More info → Run anyway

<img src="docs/img/run-1-smartscreen.png" width="620" alt="A reproduction of the blue SmartScreen warning. The link for more information and the button for running the app, which appears after pressing it, are marked with red frames (Japanese Windows)">

**At first there is no "Run anyway" button.** It appears when you press "More info".
(This picture is a reproduction.)

After this, zahyou starts. The warnings do not appear again.

<details>
<summary><b>If a gray dialog says that Smart App Control blocked the app</b></summary>

<img src="docs/img/run-2-smart-app-control.png" width="620" alt="A reproduction of the gray dialog saying that Smart App Control blocked an app that may be unsafe. It has only two buttons: OK, and one for getting apps from the Microsoft Store (Japanese Windows)">

**This is the one you cannot get past.** There are only an OK button and one for getting apps from the
Microsoft Store, and no way to allow the app on the spot, because Smart App Control blocks unsigned apps
across the board. It can be turned on on a PC where Windows 11 was newly installed.

| | What to do | The price |
|---|---|---|
| **A. Use the notebook version** | See [below](#notebook-version-for-reading-or-modifying-the-code). It does not use the exe, so it is not affected | You have to install Python and VS Code, and the notebook is in Japanese only |
| **B. Turn the feature off** | Windows Security → "App & browser control" → "Smart App Control settings" → **Off** | The whole PC loses one layer of protection |

Smart App Control is built so that **once turned off, it is hard to turn back on**
(it used to require reinstalling Windows; with recent updates installed, it can sometimes be
turned back on without that). It blocks all unsigned software, so turning it off also stops it from
protecting you against software other than zahyou. This is a decision for the person who uses the PC.
If you cannot decide, choose A.

</details>

<details>
<summary><b>If antivirus software deleted it, or you want to check that the file is genuine</b></summary>

Because it is an unsigned exe that is not yet widely distributed, it may be flagged by mistake.
If that happens, add `zahyou.exe` to the exclusions of your antivirus software.

If you want to check the contents, compare the hash of your file with the SHA256 in `SHA256SUMS.txt`, attached to
[Releases](https://github.com/Akashi3060/zahyou/releases/latest) (it is also in the text of the Release).
**You can use zahyou without checking.** This is only for those who are curious.

```powershell
Get-FileHash .\zahyou.exe -Algorithm SHA256
```

</details>

---

## How to use it — the [Analyze] tab

<img src="docs/img/en/app-analyze.png" width="860" alt="The Analyze tab of zahyou. At the top are the path of the image and the Run analysis button; on the left the settings for the target, the telescope and the analysis; at the upper right three large numbers; and below them the image with its stars circled in green, a yellow circle around the target and a red arrow">

All you normally touch is **the left column** and **Run analysis**.

1. Choose an image with **Browse...** (FITS / FIT / JPEG / PNG / TIFF; you can also drag it onto the window)
2. Enter the target (a star name, or right ascension and declination)
3. Press **Run analysis**

If the analysis takes too long, press **Stop**. It stops at once.

### Reading the numbers

<img src="docs/img/en/app-numbers.png" width="700" alt="Distance from image center to target 1.595′, RA direction 0.916′ East, Dec direction 1.305′ North. Below them are the coordinates of the image center, the pixel scale, the field of view and the time taken">

**These three numbers are the answer.** They mean: from the point the telescope is pointing at now (the image center)
to the target, move **0.916′ east in right ascension and 1.305′ north in declination**.
The thin line below shows the coordinates of the image center, the pixel scale, the field of view and the time taken.
(This picture was taken without an internet connection, and "Took 0.1 s" is the time for solving offline.
When you are online, looking up the star name again and trying the online analysis first add to the time.)

### Two figures are shown

**Original** keeps the orientation as shot, and **North up** is realigned with north up and east left.
The latter matches the axes of an equatorial mount, so some people find it easier to read.
**The first time you use zahyou, Original** opens; if you switch, it opens with the view you chose from then on.

<img src="docs/img/en/app-northup.png" width="620" alt="The North up figure. The image is realigned with north up and east left, with a light-blue ×, a yellow circle and a red arrow drawn on it">

The light-blue **×** is the center of the image, the yellow **○** is the target, and the **red arrow** shows which way to move.

Zoom the figure with the mouse wheel and pan it by dragging.
With the buttons under the figure you can zoom in to check the positions of the stars, or save the figure as a PNG (**Fit** returns to the full view).

<img src="docs/img/en/app-toolbar.png" width="460" alt="The buttons under the figure: Fit, Back, Forward, Pan, Zoom and Save figure">

### When you are online (online analysis)

<img src="docs/img/en/app-apikey.png" width="340" alt="The Analyze box in the left column. Below the method, the search radius, three checkboxes and the time limits is the API key (nova.astrometry.net) field, whose contents are masked with dots, with Show and Reset to its right">

If **Method** in the left column is **Auto** (the default) and you have internet, zahyou first queries
[nova.astrometry.net](https://nova.astrometry.net/), and if that does not solve the image, zahyou solves it itself.

The **API key** used for the query is in the **API key** field under "Time limit" in the left column
(if the window is small, scroll the left column down to see it).
**It holds the author's key (the default) from the start, so you can use it as it is.**
To use your own key (shown on your own page after you register at nova.astrometry.net), paste it into the field.

- The field is masked. **Show** reveals the contents, and **Reset** restores the default key
- The key is stored in the settings (`%LOCALAPPDATA%\zahyou\gui.json`)
- **If you empty the field, zahyou does not query nova.astrometry.net even when you are online, and solves offline from the start**
  ("Online only" cannot start when the field is empty)

#### What is sent to nova.astrometry.net

When Method is "Auto" or "Online only", the API key field holds a key and you are online,
zahyou sends the following **without asking first**.

1. First, **the positions of the detected stars** (a list of coordinates in the image) and the size of the image.
   If the direction of the target or the pixel scale is known, hints for the search range are sent too
2. If the star positions alone do not solve it, **the image file itself** (with its file name).
   If not a single star was detected, step 1 is skipped and the image file is sent from the start

Not asking before sending is the same as in v6, but **the exe sends image files only from v7 on**.
In step 2, the v6 exe did not send the image file; it counted the stars in the image again and sent those positions once more.
The astroquery it used behaves that way when the bundled photutils is present, and for images other than FITS the online analysis failed at this point.
Only the v6 notebook version, when run without photutils, sent the image file.

From v7, both 1 and 2 are sent with the "not public" flag (`publicly_visible = n`).
(Without it, they become public by nova's default and appear in the listings of the nova site under the account name of the owner of the API key.)
**Even so, what you send to nova.astrometry.net may be seen by third parties** (zahyou cannot prevent this).
On 2026-10-18 we actually sent an image and checked as a third party who is not logged in, with these results:

| | Seen by a third party |
|---|---|
| nova's front page, Explore and image listings, and the detail page of what was sent | Not visible (the detail page is only for the owner) |
| nova's search page and user pages | The time and number of submissions, and the account name of the owner of the API key, are visible |
| If the number is known (API and files) | The solved position, orientation and pixel scale, the coordinates of the stars sent and the size of the image, the position hint, and a picture with the stars drawn as dots are visible |

When the star positions alone solve the image, the photo itself is not sent (this test was solved from the star positions, too).

**If you do not want to send anything, set Method to "Offline only" or empty the API key field.**
Either way, the analysis runs only inside zahyou, and neither the star positions nor the image are sent to nova.astrometry.net (you need the index files).

---

## Using it without internet — the [Setup] tab

<img src="docs/img/en/app-prepare.png" width="860" alt="The Setup tab. In the table of what offline analysis requires, Index files (253 files / 9.1 GB), Check (all 253 files are OK) and Overall (Offline analysis is available) are OK, and the fourth row, Crossmatch table, says Not installed (analysis works without it). Below it are the box for the index files and the checkboxes for each scale, at the upper right the box for the crossmatch table with its download button (about 2.1 GB), and below that the log">

**Just press Set up everything.** It downloads the missing index files (the recommended scales) and
verifies each one (that it is not cut off). This is needed only the first time; there is a lot to download, so it can take tens of minutes depending on your connection.
You are done when **Overall** in the table says **"Offline analysis is available"**.

The table has four rows: "Index files", "Check", "Overall" and the optional "Crossmatch table"
("Overall" says "Offline analysis is available" even without the crossmatch table). **Check status** counts the files in the folder again and verifies them again. The solver is part of zahyou, so
there is nothing else to install (up to v6, WSL and astrometry.net were also installed here).

### Two buttons for the index files

<img src="docs/img/en/app-index.png" width="420" alt="The box for the index files: the folder field, the Download the recommended set (about 9.5 GB) button, the fields for the focal length and the sensor width with the Select needed scales button, and the checkboxes for each scale starting from index-5200. Scales you already have are marked Installed">

| Button | What it installs | When to use it |
|---|---|---|
| **Download the recommended set** | Everything for fields of view of **4′ and larger** (18 scales, about 9.5 GB) | **You do not know the numbers of your equipment.** You can press it without entering anything |
| **Select needed scales** | Selects only the scales that your field of view needs (sometimes just a few hundred MB). Then press **Download selected scales** | You know the focal length and the sensor width / you want to save disk space |

Either way, **scales you already have are not downloaded again** (they are marked "Installed" in the list).
If you stop partway, pressing the button again resumes the download.
(The 2 scales outside the recommended set are index-5200 and 5201, which together come to 24.6 GB.)

### Crossmatch table (optional)

Press **Download the crossmatch table** (about 2.1 GB) in the "Crossmatch table (Gaia DR4, optional)" box at the upper right,
and it goes into the same folder as the index files (the file `gaia-dr4-g16.zgaia`). If you stop partway, pressing it again resumes the download,
and when it finishes the contents are verified (SHA256).

- With the table, star positions can be looked up without internet from HIP, TYC, UCAC4, SAO, XZ and ZC catalog numbers (in under 1 ms).
  Besides `SAO 98765`, `XZ 12345` and `ZC 1234`, the forms used in Occult's lunar occultation predictions also work (`R1234` = ZC, `S98765` = SAO, `X12345` = XZ).
- Positions come from Gaia DR4 (epoch J2017.5), from Gaia DR3 if the star is not there, and from the original catalog (Hipparcos, Tycho, UCAC4 and so on) for stars not in Gaia.
  The result of the lookup shows which catalog the position comes from.
- Other names (such as HD) are looked up online as before, and the position is then refined with the Gaia stars of this table down to about G 16 mag.
- The table is distributed under CC BY-NC 3.0 IGO (non-commercial) ([License](#license)). How it was made and checked is described in [docs/gaia-dr4-local.md](docs/gaia-dr4-local.md).

### Where to keep the index files

You can change the folder in the index files box (the default is `C:\AstrometryData`).

- **Keep them on an internal disk of the PC.** This is the most reliable.
- If you keep them on an external drive (such as a USB SSD), **do not unplug it during an analysis**.
  zahyou keeps reading the index files little by little while it solves, so if the drive is unplugged or becomes unreadable,
  zahyou may simply close (for an index file that has not been read yet, it may instead say that the file cannot be opened right now
  and go on without it). Unplug the drive only after the analysis has finished.
- We do not recommend shared folders on a network, such as a NAS. A lost connection has the same effect as unplugging the drive,
  and there is no complete protection against another PC rewriting the files while they are in use.

---

## Using it in the dark

Press **☽ Dark** at the lower right, and the window, the title bar and the inside of the figures all turn dark,
so the screen does not dazzle you while observing. **This is remembered for the next time you open zahyou.**

<img src="docs/img/en/app-dark.png" width="860" alt="The Analyze tab in the dark theme. The background, the fields and even the inside of the figure are dark">

---

## When you do not know the target — fully blind

If you choose **None (fully blind)** for the target, zahyou finds **only where the image is pointing**,
without a target. No arrow is shown.

<img src="docs/img/en/app-target.png" width="300" alt="The Target box, with three choices: By star name, By RA / Dec and None (fully blind)">

The three numbers at the top change to **the right ascension and declination of the image center and the pixel scale**.

<img src="docs/img/en/app-blind-numbers.png" width="700" alt="The three numbers when fully blind: Image center (RA) 4h07m33.9s, Image center (Dec) +41d57m52s, Pixel scale 1.461″/px">

When you cannot tell whether the target is outside the frame, check the pointing with this first.
Once you have the pixel scale, you can also work back to the focal length.

---

## If you need help — the [Help] tab

<img src="docs/img/en/app-help.png" width="860" alt="The Help tab. At the top is the Update box (the current version, Check for updates, Update and Check at startup), and below it a guide: How to use, Reading the numbers, Using it without internet and so on">

It describes the main steps and where the settings are kept.
**You can also switch to a new version here with Check for updates and then Update** ([see below](#updating)).
Open "Bundled software notices" at the very bottom to read the list of the libraries in the exe and their licenses.

### Other details

| | |
|---|---|
| Size | About 14 MB (one file) |
| System requirements | A laptop running Windows 11 (**x64**) with at least 8 GB of RAM (16 GB recommended) ([see below](#system-requirements)) |
| Offline analysis | Just download the index files on the [Setup] tab (a few hundred MB to about 9.5 GB, depending on the field of view) |
| Crossmatch table (optional) | If you install it on the [Setup] tab, Gaia positions can be looked up from HIP, TYC, UCAC4, SAO, XZ and ZC catalog numbers without internet in under 1 ms (all the numbers of these catalogs and the stars of Gaia DR4 down to about G 16 mag, about 2.1 GB; [docs/gaia-dr4-local.md](docs/gaia-dr4-local.md)) |
| Proper names of stars | For the 675 names approved by the IAU (such as `Sirius`, `Vega` and `Proxima Centauri`), differences in upper and lower case, full-width characters, diacritics (`Mönch` and `Monch`), spaces, hyphens and apostrophes are ignored. A name is converted to a HIP number or the like and looked up, so with the crossmatch table you get the Gaia position without internet; with neither the table nor the internet, the coordinates in the built-in list (J2000) are used. Names in katakana do not work |

What happens inside is described in **[docs/rust-port.md](docs/rust-port.md)** (the exe) and
**[docs/design-native-solver.md](docs/design-native-solver.md)** (how images are solved).

---

# System requirements

zahyou is made for **a laptop running Windows 11 with at least 8 GB of RAM**.

| | |
|---|---|
| OS | Windows 11 (**x64**). Not checked on Windows 10 |
| Memory | 8 GB or more (16 GB recommended). zahyou alone uses about 0.5 GB while showing a 24-megapixel image, so 8 GB should be enough (see "Measurements" below) |
| Disk | `zahyou.exe`, about 14 MB, plus the index files (1.2 GB for the basic set, 9.1 GB if you go down to 4′) |
| Graphics | **DirectX 12** (default). It draws with the GPU that the primary display is connected to (normally the integrated GPU on a laptop). If that cannot be opened, it switches automatically to OpenGL, and if that also fails, to software rendering (WARP) |
| Window size | The window can be shrunk to 1000 × 660 |
| Internet | For offline analysis only, just when you download the index files |

> **Checked on two PCs.**
> - **Laptop** (Core i7-1360P, 16 GB RAM, 1 TB SSD): v7 ran smoothly.
> - **Desktop PC** (Core Ultra 7 265K, 20 threads, Windows 11): the "Measurements" below were made on this PC. We checked drawing with both an NVIDIA GeForce RTX 3060 and
>   the integrated Intel Graphics, and checked the switching of the drawing method (DirectX 12 → OpenGL → software rendering) by deliberately making each one fail.
>   v8 to v13 were checked on this PC.
>
> **We have not checked a PC with 8 GB of RAM yet.** If none of the drawing methods can be opened, the reason is shown in a message box.

You can also choose the drawing method yourself (for example, add one of these to the end of the target of a shortcut).

| Option | Drawing method |
|---|---|
| `--glow` | Draw with OpenGL (no other method is tried even if it cannot be opened) |
| `--dx12` | Draw with DirectX 12 (same as above) |
| `--gpu low` / `--gpu high` | DirectX 12, using the integrated / discrete GPU first |
| `--gpu warp` | DirectX 12 software rendering (does not use the GPU; slow) |

To set the language when starting, add `--lang en` or `--lang ja`.

> **There is no build for Windows on ARM.**
> `zahyou.exe` is an x64 exe. We have not checked how it behaves on ARM machines such as those with Snapdragon X.

<details>
<summary><b>Measurements</b></summary>

Measured on 2026-10-16 on a **Core Ultra 7 265K (20 threads) with Windows 11** while no other heavy work was running.
The table in "Startup and size" was measured with the v13 exe on 2026-12-19, and the lines that say "in v8" with a build containing the speedups of v8 on 2026-10-24, both on the same PC.
"Python" is the Python engine used by the notebook version (the reference implementation in `dev/`), measured on the same PC.
The detailed conditions are in sections 7.3, 9.3 and 10.6 of [docs/rust-port.md](docs/rust-port.md)
(the analysis times are in section 7.3; measuring them again with the beta version showed no difference).

### Analysis time (from loading the image to the figures)

No focal length or hint was given, and all the index files from 4′ to 2000′ (253 files) were in place.
The "exe (v7)" column was measured with a development exe of v7 (2026-10-16; the analysis itself is the same as in v7) and has not been measured again with the v8 to v13 exe.
v8 and later are faster (for 24 megapixels, the whole process except matching went from 0.95 to 0.73 seconds, and matching in hard cases became 1.5 to 1.6 times faster;
this is described in section 13.4 of [docs/rust-port.md](docs/rust-port.md) and is not the same measure as in this table).
v11 adds the time for applying the median filter and detecting the stars again before solving (about 0.03 seconds for 2 megapixels, about 0.3 seconds for 24 megapixels).

| Image | Pixels | exe (v7) | Python |
|---|---|---|---|
| One video frame (FITS), with a target | 968 × 548 | 0.12 s | 2.13 s |
| Same, no target | 968 × 548 | 0.09 s | 0.69 s |
| 16-bit FITS (IMX432), no target | 1608 × 1104 | 0.11 s | 1.54 s |
| Star chart drawn by charting software (PNG), no target | 2015 × 1001 | 0.31 s | 5.75 s |
| FITS of a comet (C2025A6), no target | 2704 × 1536 | 0.36 s | 6.09 s |
| Synthetic 24-megapixel image, with a target | 6000 × 4000 | 1.12 s | 37.1 s |
| Same, no target | 6000 × 4000 | 1.07 s | 20.5 s |
| Wrong focal length (2500 mm entered, actually 818 mm), no target | 968 × 548 | 26.3 s | 132.4 s |

The time for the figures in Python covers making them (not drawing them on the screen or saving them as PNG).
An image that cannot be solved is searched until the time limit (300 seconds by default); the limit was exceeded by no more than 0.006 seconds.
Pressing Stop during an analysis stopped it in 0.03 seconds.

### Startup and size

| | exe (v13) | v6 exe |
|---|---|---|
| Startup | 0.38 to 0.42 s until the first frame is drawn (DirectX 12, 3 runs)<br>0.26 to 0.33 s (OpenGL, 3 runs)<br>(It varies from day to day with the state of the PC. The v12 records were 0.41 to 0.42 s and 0.69 to 0.74 s) | About 4 s until the window appears |
| Size | 14,361,600 bytes (about 14 MB) | About 102 MB |
| Files unpacked at every start | None | 232 MB |

### Memory and drawing

Memory used by zahyou alone (private) and the working set (total). A synthetic FITS image was opened and the figure was zoomed and panned;
the values are the median of 3 runs (NVIDIA GeForce RTX 3060). Unless noted otherwise, the numbers in the table and in the list below were measured with a development exe of v7 (2026-10-16; the analysis itself is the same as in v7).

| | DirectX 12 (default) | OpenGL |
|---|---|---|
| Just showing the window (3 seconds after startup) | 248 / 175 MB | 131 / 128 MB |
| Showing the figure of a 24-megapixel image (6000 × 4000) | 529 / 324 MB | 457 / 310 MB |
| Showing the figure of a 61-megapixel image (9504 × 6336) | 906 / 549 MB | 826 / 493 MB |

- The peak private memory at the moment a 61-megapixel image is loaded was 1,289 to 1,458 MB (DirectX 12).
- With the integrated GPU (Intel Graphics), the picture being drawn is kept in RAM, so the working set is larger (948 MB while showing 61 megapixels).
- The median interval between frames while zooming and panning was one screen refresh (13.3 ms at 75 Hz)
  for both 24 and 61 megapixels, with DirectX 12, OpenGL and the integrated GPU alike.
- In v8, the peak private memory while loading, preprocessing, detecting the stars of and preparing the display (reduced copies) of a 24-megapixel image
  went from 583 MB to 430 to 491 MB (the stages of solving and making the figures are not included)
  (section 13.4 of [docs/rust-port.md](docs/rust-port.md); not the same measure as in the table above).
- The memory for the analysis itself (compared with the Python engine) is in section 7.3 of [docs/rust-port.md](docs/rust-port.md)
  (measured before the drawing method took its present form).

We have not measured with different numbers of CPU cores.

### Disk space

| What it is for | Size | When you need it |
|---|---|---|
| `zahyou.exe` | About 14 MB | Always |
| Settings and remembered values | A few KB | Always |
| Index files, basic set (11′ to 2000′) | 1.2 GB | For offline analysis |
| + down to 4′ (5204 / 5203 / 5202) | 9.1 GB in total | Long focal lengths, cropped frames |
| + down to 2′ (5201 / 5200) | 34 GB in total | Even narrower fields |
| Crossmatch table (Gaia DR4) | About 2.1 GB | Optional. For looking up HIP, TYC, UCAC4, SAO, XZ and ZC catalog numbers without internet |

**The narrower the field of view, the more space it takes.** Of the 9.1 GB, 7.0 GB is index-5202 and 5203 (4′ to 8′).
If you do not need to go down to 4′, the size drops by an order of magnitude.
If you install from the zip files on the distribution page, you also need free space for the zip while unpacking (not if you download on the [Setup] tab).

</details>

## Comparison with other plate solvers

On 2026-10-21 to 24, the author had zahyou, astrometry.net 0.98 (WSL) and ASTAP solve 64 real images taken with the author's equipment (0.22 to 0.71° high, 4.2 megapixels or less)
on the author's PC (Core Ultra 7 265K), with the same budget of about 1 minute per image. No hints (neither position nor scale) were given, and the first answer was counted.
zahyou used 20 threads and the index files down to 4′ (9.1 GB). zahyou was measured with v7 and has not been measured again with v8 to v13 (with v11 we solved the same 64 images again and confirmed that the answers are the same as with v10; v12 and v13 did not change the analysis).

| | Correct | Wrong | How many times faster zahyou is (median) |
|---|---|---|---|
| zahyou v7 | 64 / 64 | 0 | — (median 0.18 s) |
| astrometry.net (default settings) | 52 / 64 | 2 | 25.1 |
| astrometry.net (`--downsample 2`) | 62 / 64 | 0 | 6.4 |
| astrometry.net (the sequence of settings tried by v6) | 61 / 64 | 0 | 4.8 |
| ASTAP (CLI-2025.11.19, star database H18) | 39 / 64 | 1 | 69.1 |
| ASTAP (CLI v2026.09.19, star database D80) | 38 / 64 | 8 | 60.3 |

- With default settings the difference looks large, but **just adding `--downsample 2` brings astrometry.net to 62 images with no wrong answers.**
  The remaining difference is 2 to 3 images (PNG star charts and real images with few stars), and the difference in speed shrinks to 5 to 6 times.
  Most of the speed comes from running in parallel: with 1 thread zahyou is 3.0 times faster (and slower on 2 of the 62 images), and in CPU time the two are about equal.
- Even with the configuration recommended for ASTAP (D80 and the current CLI), narrow fields under 0.3° high were still hard to solve (the increase in wrong answers comes from the version of the CLI).
- **zahyou also loses in some respects.**
  With the position and the scale given, ASTAP is faster (median 0.05 s against 0.16 s, on all 59 images).
  The index files take 9.1 GB down to 4′, about 10 times as much as ASTAP (H18).
  For an image that cannot be solved, zahyou uses all 20 threads for about 1 minute before giving up (ASTAP takes 1 to 34 seconds).

Four solvers that are free to use on Windows were also measured with the same images and the same 1-minute budget (2026-10-24).

| | No hints | Median time of correct answers | With position and scale | Median time of correct answers |
|---|---|---|---|---|
| zahyou v7 | 64 / 64 | 0.176 s | 64 / 64 | 0.156 s |
| seiza 0.42.1 | 53 / 64 | 0.110 s | 37 / 64 | 0.177 s |
| arcsec 0.7.1 | 31 / 64 | 0.235 s | 45 / 64 | 0.0712 s |
| Watney 2.0.1 | 28 / 64 | 0.969 s | 28 / 64 | 0.292 s |
| ANSVR 0.22 | 46 / 64 | 11.1 s | 60 / 64 | 6.30 s |

- None of the four gave a wrong answer. Only zahyou solved all the images.
- **zahyou loses on the time for solved images.** The median was faster for seiza without hints (0.110 s) and for arcsec with position and scale (0.0712 s).
- For seiza with position and scale, only its star data down to Gaia G ≤ 15 was used. arcsec used an index made from the author's copy of ASTAP's D80.

Even on the same PC and with the same images, the numbers change with the configuration and the choice of images. The author made these measurements, with images from the author's own equipment.
The detailed results, with tables for each configuration, memory use and star chart images, are in the wiki (in Japanese): [Comparison with other software](https://github.com/Akashi3060/zahyou/wiki/ほかのソフトとの比較).

---

# Notebook version (for reading or modifying the code)

This is **the same way of solving, written in Python**, for people who want to follow or modify it.
The exe (Rust) and the notebook version (Python) are separate programs, but we compared them in 20 cases and confirmed
that they give the same answers for the same images (section 7.2 of [docs/rust-port.md](docs/rust-port.md)).
The exe is 5 to 33 times faster, depending on the image (see "Measurements" above).

**The notebook, its messages and its instructions are in Japanese only**, so only an outline is given here.
The full steps are in the [Japanese README](README.md#ノートブック版中身を読んだり書き換えたい人へ). **If you use the exe, you do not need this.**

| File | Contents |
|---|---|
| `zahyou_v13.ipynb` | The user interface (three short cells) |
| `zahyou_engine.py` | The analysis (you do not need to open it) |

Download both from [Releases](https://github.com/Akashi3060/zahyou/releases/latest) and **put them in the same folder** (one alone does not work).
You need Python 3.11 or later and an editor that runs Jupyter notebooks, such as VS Code with its Python and Jupyter extensions.

1. Open `zahyou_v13.ipynb`. The first time only, remove the `#` from the lines of **cell A** that start with `!pip install`, run the cell, and put the `#` back:

   ```
   !pip install astroquery astropy matplotlib Pillow reproject ipywidgets scipy
   !pip install zahyou-native --no-index --find-links https://github.com/Akashi3060/zahyou/releases/expanded_assets/v13
   ```

   The second line installs the package that makes offline analysis faster with the same Rust solver as the exe (Windows, Mac and Linux). The notebook works without it, but some star patterns may then not be solved in time.
2. Run **cell B** and choose an image with its button.
3. Enter the target in **cell C** and run it. The result and the arrow appear below. From the second time on, just run cell C again.

The settings you will use most in cell C:

| Setting | Meaning |
|---|---|
| `INPUT_MODE` | How the target is given: by name (`'STAR_NAME'`), by right ascension and declination (`'COORDS'`), or no target (`'NONE'` = fully blind) |
| `TARGET_STAR_NAME` | The name of the target. Catalog names such as UCAC4 and TYC, and common names, can be used |
| `FOCAL_LENGTH_MM` | The focal length of the telescope. **It works without this**, but offline analysis is faster and more reliable with it |
| `INDEX_DIR` | The folder with the index files, if it is not `C:\AstrometryData` (only for offline analysis) |

For offline analysis, the notebook uses the same index files as the exe. The easiest way to get them is the [Setup] tab of the exe.

---

## When things do not work

These are for the exe. If you use the notebook version, see the [Japanese README](README.md#うまくいかないとき).

| Symptom | What to do |
|---|---|
| You do not know where the target is | Choose "None (fully blind)" for the target to find only where the image is pointing |
| A cropped image is not solved | Star patterns can only be as large as **the shorter side** of the image. You need the index files that fit the field of view of the shorter side (section 4.1 of the user guide) |
| "No image is selected." | Press Browse... on the [Analyze] tab and choose an image, or drag it onto the window |
| The analysis fails (too few stars) | Expose longer, focus, and check for clouds. The log shows how many stars were detected |
| The analysis fails (the field of view does not match) | Add index files using the table in section 4.2 of the user guide. The message shown on failure gives the names of the files you need |
| Offline, it says that the index files are missing or damaged | Check the folder (the field on the [Setup] tab; `C:\AstrometryData` by default). Delete files that were cut off and download them again (**Check status** on the [Setup] tab verifies them) |
| "The index file cannot be opened right now, so it will not be used in this search" | Another program has that index file open for writing (for example while it is being copied or unpacked). Wait until it finishes and solve again. This also appears when the files are on an external drive or a NAS that was unplugged or disconnected during the analysis. Connect it again and solve again ([Where to keep the index files](#where-to-keep-the-index-files)) |
| zahyou closes during an offline analysis | The index files may be on an external drive or a NAS that became unreadable partway. Move them to an internal disk, or do not unplug the drive during an analysis ([Where to keep the index files](#where-to-keep-the-index-files)) |
| "Not solved even with the median-filtered image" | Points smaller than a star, such as hot pixels, seem to have been detected as stars (common in long exposures without dark-frame correction). If you have an image with dark-frame correction, solve that one |
| Offline analysis is very slow | Enter the focal length in the left column. This fixes the search range and makes it much faster |
| "The API key is empty." appears and "Online only" does not start | The API key field is empty. Press Reset to restore the default key, or enter your own ([When you are online](#when-you-are-online-online-analysis)) |
| The window does not open and a message box appears | zahyou tries DirectX 12, OpenGL and software rendering in this order, and shows the reason in a message box if none of them can be opened. Updating the graphics driver may help |
| Moving the figure is slow, or the display looks wrong | Try another drawing method (`--glow` and `--gpu` in [System requirements](#system-requirements)). When you report it to the author, please include the second line of the Log on the [Analyze] tab (it starts with "Rendering:") |

For more, see chapter 6, "When things do not work", of the
[user guide](zahyou-manual-v4-en.pdf).

---

## Updating to a new version / uninstalling

### Updating

**Just press Check for updates and then Update on the [Help] tab.**
zahyou asks GitHub whether there is a new version, and if so downloads it, replaces the old one and restarts.
Before replacing it, zahyou **checks the size and the SHA256** of the download and discards it if they do not match.

The previous version stays beside it as `zahyou.exe.old` only during the replacement and **is deleted the next time you start zahyou**
(up to v6 it was left as `zahyou.exe.bak`). To go back to a previous version, download it from
[Releases](https://github.com/Akashi3060/zahyou/releases).

zahyou also checks automatically when it starts (and tells you only when there is a new version).
To stop this, clear the checkbox in the same place.
If `zahyou.exe` is in a place that cannot be written to (such as Program Files), the button cannot replace it.

To update by hand, just download the new `zahyou.exe` from [Releases](https://github.com/Akashi3060/zahyou/releases/latest)
and overwrite the old one.

Your settings (target, focal length, theme, API key), remembered coordinates and pixel scales all carry over.
If you had set the method to "Offline (WSL) only" in v6, v13 reads it as "Offline only"
(it is written to the settings file in the same form as in v6, so the method does not change even if you go back to v6).
**The index files can stay as they are**, too (the same files as in v6, in the same place).
The window title shows the version you are using (such as `zahyou v13 — …`; the v7 exe shows `zahyou v7.0.0 — …`).

### Updating from v7 to v12

- **Check for updates and then Update on the [Help] tab takes you straight to v13** from any of these versions, without going through the versions in between.
- The old exe stays beside it as `zahyou.exe.old` only during the replacement and is deleted when you start v13.
- Your settings, remembered coordinates, index files and crossmatch table can be used as they are. zahyou starts in Japanese; switch it to English in the bottom bar.
- **To go back**, download `zahyou.exe` of that version from [Releases](https://github.com/Akashi3060/zahyou/releases) and overwrite the new one.
  Your settings can be used as they are. v12 and earlier do not have the language setting, and saving the settings there erases it (v13 then starts in Japanese the next time). v11 and earlier do not use the crossmatch table (you can leave it where it is).
- **If you used a beta version (v7.0.0-beta.N)**, its Check for updates offers v7 (a beta looks only for the same major version).
  After switching to v7, press Check for updates and then Update once more to get v13.

### Updating from v6

- **Check for updates and then Update on the [Help] tab of v6 takes you straight to v13.**
- The v6 exe stays beside it as `zahyou.exe.bak` (about 102 MB). v13 does not delete it, so you can delete it once v13 works.
- Your settings, remembered coordinates and index files can be used as they are.
- astrometry.net in WSL is no longer needed for offline analysis (how to remove it is [described below](#astrometrynet-installed-in-wsl-by-v6)).
- **To go back to v6**, put the `zahyou.exe` of v6 back (rename `zahyou.exe.bak` to `zahyou.exe`). Your settings can be used as they are.
  v6 does not use the value of the API key field, and saving the settings in v6 erases it (the default key is back the next time you open v13).

For the notebook version, replace **both** the notebook (`zahyou_v13.ipynb`) and `zahyou_engine.py`,
open the notebook again and start from cell A (they work as a pair). You can delete the notebooks of older versions.

### Uninstalling

Nothing was installed, so **you only delete what you put there**.

| What to delete | Where | Size |
|---|---|---|
| The program | Where you put `zahyou.exe` | About 14 MB |
| Settings and remembered values | `%LOCALAPPDATA%\zahyou` (explained below) | A few KB |
| Index files (and the crossmatch table) | `C:\AstrometryData` | Several GB |

`%LOCALAPPDATA%` is how Windows writes a place like this:

```
%LOCALAPPDATA%\zahyou

  ↓ if your Windows user name is taro

C:\Users\taro\AppData\Local\zahyou
```

**`AppData` is a hidden folder**, so you will not find it by opening `C:\Users\(your name)`.
Type `%LOCALAPPDATA%\zahyou` in the **address bar** of File Explorer, or press **the Windows key + R** and type the same thing,
and it opens directly.
If you do not know your user name, open `C:\Users`.
The [Help] tab shows the actual location on your PC.

### astrometry.net installed in WSL by v6

Up to v6, the [Setup] tab (`dev\setup_wsl.ps1` for the notebook version) installed astrometry.net in Ubuntu in WSL for offline analysis.
**It is not used from v7 on.** It does no harm to leave it. To remove it, run **one of the two** in the Ubuntu terminal:

```bash
# (1) Remove astrometry.net (its settings file is removed too, and so is the backup that zahyou left)
sudo apt remove --purge astrometry.net
sudo rm /etc/astrometry.cfg.bak-zahyou
```

```bash
# (2) Keep astrometry.net for other uses and only restore its settings to what they were before zahyou changed them
sudo cp /etc/astrometry.cfg.bak-zahyou /etc/astrometry.cfg
sudo rm /etc/astrometry.cfg.bak-zahyou
```

`.bak-zahyou` is the backup that v6 made automatically before it changed `/etc/astrometry.cfg`.
`--purge` in (1) also removes `/etc/astrometry.cfg`, so there is no need to restore the backup afterwards.

**WSL itself is used for other things too, so check carefully before removing it.**
If you installed it only for zahyou and use it for nothing else, `wsl --unregister Ubuntu` removes Ubuntu
(everything inside it is erased and cannot be recovered), and `wsl --uninstall` removes WSL itself from Windows.

---

## For those interested in the internals

The documents are in Japanese.

- [`docs/rust-port.md`](docs/rust-port.md) — design, tests and measurements of the exe (Rust version)
- [`docs/design-native-solver.md`](docs/design-native-solver.md) — design of zahyou's own solver (the Python version is the reference)
- [`docs/index-format.md`](docs/index-format.md) — the format of the index files, worked out by reading actual files
- [`rs/`](rs/) — source of the exe (a cargo workspace). How to build and test it is in [rs/README.md](rs/README.md)
- [`CODE_REVIEW_v5.md`](CODE_REVIEW_v5.md) — what was broken in v5 and what v6 fixed
- [`dev/`](dev/) — the sources from which `zahyou_v13.ipynb` and `zahyou_engine.py` are generated (including the solver, `solver_*.py`),
  test scripts, a script for downloading index files, and the scripts that typeset the user guides

```
cd rs && cargo build --release -p zahyou   # Build the exe (Rust of MSYS2 UCRT64; see rs/README.md)
cd rs && cargo test --workspace            # Tests of the exe
python dev/build_nb.py             # Regenerate zahyou_engine.py and zahyou_v13.ipynb (cell contents only) in the top folder
python dev/test_robust.py          # Can stars be detected in various kinds of images?
python dev/test_solver_synth.py    # Solve star fields with known answers, made from the index files, with zahyou's own engine
python dev/test_solver_real.py     # Solve real images and compare with the answers obtained with v6 (see the note below)
python dev/make_manual.py          # Typeset the Japanese user guide (PDF)
python dev/make_manual_en.py       # Typeset the English user guide (PDF)
python rs/tools/shoot_docs.py      # Take the screenshots for the README and the user guide with the exe (--lang en for English)
python rs/tools/make_release_assets.py --exe <zahyou.exe> --out <folder>   # Collect and check the Release assets and make SHA256SUMS.txt
```

The tests are listed in [dev/README.md](dev/README.md) and [rs/README.md](rs/README.md).
The real images for `test_solver_real.py` are not in the repository. On PCs other than the author's, only the images of `dev/tcase`
made by `test_robust.py` (images that must not be solved) are run. Other images are run if you place them in the repository
(such as `dev/realcase`, which is not in git) or under the folder given by the environment variable `ZAHYOU_TEST_IMAGES`
(your home folder by default), arranged as in the `path` entries of the answer file `dev/solver_truth.json`.
If an image under `Downloads/…` is not there, a copy with the same arrangement (`Documents/claude/zahyou/testdata/images/Downloads/…`, where the author keeps them) is also tried.
If not a single image that should be solved was run, the script says so and ends with exit code 2.

---

## License

The source code of zahyou itself is under the **MIT License** ([LICENSE](LICENSE)).
You may use, modify and redistribute it freely. Just keep the copyright notice.

> Copyright (c) 2025-2026 Yoshitaka Fujikawa /
> AstroKIT, Kyushu Institute of Technology

**This does not cover bundled items and external data.**
The list of the third-party software in `zahyou.exe`, how the items that are not bundled
(index files and star catalogs) are treated, and the sources of the solving method are collected in
**[rs/THIRD-PARTY-NOTICES.md](rs/THIRD-PARTY-NOTICES.md)**
(the same text can be read on the [Help] tab of the exe).

| | |
|---|---|
| Code of zahyou | MIT (including the offline solver, `rs/crates/zahyou-solver` and others, and `dev/solver_*.py` of the Python version) |
| The 213 Rust crates in `zahyou.exe` and the default fonts of the window | MIT / Apache-2.0 / BSD / ISC / Zlib / SIL OFL and others (**no GPL, LGPL or MPL**). The GCC runtime library that is linked in is under the GPL with the Runtime Library Exception, which puts no restriction on how the exe is distributed |
| Method of offline analysis | The method of astrometry.net (Lang et al. 2010), rewritten by the author on the basis of notes made from the paper, the public documents of astrometry.net and the BSD-3 parts of its source (no code was copied, and the GPL parts were not read). No code of astrometry.net is included or called |
| Index files | **Not bundled with the exe.** The [Setup] tab of the exe downloads them from the original sources (nersc / data.astrometry.net). The zip files on the distribution page for the notebook version are the original files repacked by the author without changes. They are derived from Tycho-2 and Gaia DR2, and the terms of those catalogs apply as they are (Gaia data are under CC BY-NC 3.0 IGO; commercial use requires permission from ESA, and the credit is ESA/Gaia/DPAC) |
| List of proper names of stars | Included in the exe (`rs/crates/zahyou-net/data/iau-star-names.tsv`, 675 names). The names are from the IAU WGSN (the names themselves are in the public domain), and the designations, catalog numbers and coordinates are from CDS/SIMBAD (ODbL). Not covered by the MIT License (sources: [rs/crates/zahyou-net/data/README.md](rs/crates/zahyou-net/data/README.md)) |
| Crossmatch table | **Not bundled with the exe.** Used only if you install it on the [Setup] tab. The author made it from Gaia DR4, DR3 and other data, under **CC BY-NC 3.0 IGO** (non-commercial, with attribution; the credit is ESA/Gaia/DPAC, and ESA for Hipparcos and Tycho; commercial use requires permission from ESA). The HIP, TYC, UCAC4, SAO, XZ and ZC numbers, and the positions of stars that could not be matched to Gaia, are from Hipparcos, Tycho-2, Tycho-1, UCAC4, XZ80Q (VizieR I/291), XZ80N, SAO and SIMBAD. XZ80P and the digitized original ZC are used only as clues for linking numbers to stars (the sources are listed in [rs/THIRD-PARTY-NOTICES.md](rs/THIRD-PARTY-NOTICES.md), and how the table was made is in [docs/gaia-dr4-local.md](docs/gaia-dr4-local.md)) |

The Python libraries used by the notebook version (installed with pip) are under their own licenses.

## Sources

- Method of offline analysis: Lang, D., Hogg, D. W., Mierle, K., Blanton, M., & Roweis, S. 2010, AJ 139, 1782
  ([Astrometry.net](https://astrometry.net/))
- Online analysis: the web service of Astrometry.net (nova.astrometry.net)
- Index files: [5200 series LITE](https://portal.nersc.gov/project/cosmo/temp/dstn/index-5200/LITE/)
  (Gaia DR2 + Tycho-2) / [4100 series](https://data.astrometry.net/4100/) (Tycho-2)
  - Tycho-2: Høg, E. et al. 2000, A&A 355, L27
  - Gaia: Gaia Collaboration, Prusti, T. et al. 2016, A&A 595, A1 / Gaia Collaboration, Brown, A. G. A. et al. 2018, A&A 616, A1
- Coordinates from star names: SIMBAD and VizieR (CDS, Strasbourg)
- Proper names of stars: IAU Working Group on Star Names (WGSN), IAU Catalog of Star Names (names approved up to 2026-11-30, obtained from exopla.net) / designations, catalog numbers and coordinates: CDS/SIMBAD (Wenger, M. et al. 2000, A&AS 143, 9)
- Crossmatch table: Gaia DR4 and DR3 (ESA/Gaia/DPAC) / UCAC4: Zacharias, N. et al. 2013, AJ 145, 44 / Tycho-2 (as above) /
  Hipparcos: van Leeuwen, F. 2007, A&A 474, 653 / Hipparcos (1997 version) and Tycho-1: ESA 1997, ESA SP-1200 /
  XZ80Q: Herald, D. 2003, VizieR I/291 / XZ80N: Dunham, D. W., Warren, W. H. Jr. 1995, VizieR I/201 /
  SAO: SAO Staff 1966, VizieR I/131A / VizieR: CDS/VizieR (doi:10.26093/cds/vizier)
- exe: egui and eframe / wgpu / tiny-skia / image / ureq and rustls / rayon / memmap2 and others (listed in rs/THIRD-PARTY-NOTICES.md)
- Notebook version: Astropy / SciPy / NumPy / matplotlib / Pillow / reproject

> This research has made use of the SIMBAD database and the VizieR catalogue
> access tool, operated at CDS, Strasbourg, France.

> This work has made use of data from the European Space Agency (ESA) mission
> Gaia (https://www.cosmos.esa.int/gaia), processed by the Gaia Data Processing
> and Analysis Consortium (DPAC, https://www.cosmos.esa.int/web/gaia/dpac/consortium).
> Funding for the DPAC has been provided by national institutions, in particular
> the institutions participating in the Gaia Multilateral Agreement.
