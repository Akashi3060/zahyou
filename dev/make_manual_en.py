"""
Builds the English edition of the zahyou Installation and User Guide v4 as a PDF.
(Translated from make_manual.py. GUI (desktop app) only: the Jupyter notebook chapters are not included.
 v4 = zahyou v13 (Cargo version 13.0.0, version name in the window "v13"). The English edition was added in v13. The manual version stays v4.
 Analysis times and memory figures were measured with a development exe of v7 (2026-10-16);
 the exe size and startup time were measured with the v13 exe on 2026-12-19.)

  python make_manual_en.py [output.pdf]

The font is Noto Sans JP (SIL Open Font License, no embedding restrictions); it covers Latin text too.
If dev/fonts has no static weights, they are made from the Windows variable font (see make_manual.py).
"""
from __future__ import annotations

import os
import sys

from reportlab.lib import colors
from reportlab.lib.pagesizes import A4
from reportlab.lib.styles import ParagraphStyle
from reportlab.lib.units import mm
from reportlab.platypus import (BaseDocTemplate, Frame, Image, KeepTogether,
                                NextPageTemplate, PageBreak, PageTemplate,
                                Paragraph, Spacer)
from reportlab.platypus.tableofcontents import TableOfContents

import manual_style as ms
from manual_style import (ACCENT, CONTENT_W, HRule, INK, JP, JPB, MARGIN,
                          MUTED, PAGE_H, PAGE_W, RULE, S, TocMark,
                          callout, code_block, h1, h2, table)

HERE = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.join(HERE, "assets")
VERSION = "v4"
DATE = "December 2026"
TITLE = f"zahyou \u2014 Installation and User Guide {VERSION}"

# ------------------------------------------------------------ font setup ---
FONT_DIR = os.path.join(HERE, "fonts")


def _ensure_noto():
    """Body font. Cuts Regular / Bold out of the variable font bundled with Windows."""
    if os.path.exists(os.path.join(FONT_DIR, "NotoSansJP-Regular.ttf")):
        return
    from fontTools.ttLib import TTFont as FTFont
    from fontTools.varLib import instancer
    src = r"C:\Windows\Fonts\NotoSansJP-VF.ttf"
    if not os.path.exists(src):
        raise SystemExit(
            "Noto Sans JP was not found.\n"
            "  Get it from https://fonts.google.com/noto/specimen/Noto+Sans+JP and put\n"
            f"  NotoSansJP-Regular.ttf and -Bold.ttf in {FONT_DIR}.")
    for name, wght in (("NotoSansJP-Regular.ttf", 400),
                       ("NotoSansJP-Bold.ttf", 700)):
        f = FTFont(src)
        instancer.instantiateVariableFont(f, {"wght": wght}, inplace=True,
                                          updateFontNames=True)
        f.save(os.path.join(FONT_DIR, name))
        print(f"  created font: {name}")


def _ensure_hackgen():
    """Monospaced font for code boxes. Copied from the installed fonts."""
    import shutil
    need = ("HackGen-Regular.ttf", "HackGen-Bold.ttf")
    candidates = [os.path.expandvars(r"%LOCALAPPDATA%\Microsoft\Windows\Fonts"),
                  r"C:\Windows\Fonts"]
    for n in need:
        dest = os.path.join(FONT_DIR, n)
        if os.path.exists(dest):
            continue
        src = next((os.path.join(d, n) for d in candidates
                    if os.path.exists(os.path.join(d, n))), None)
        if src is None:
            raise SystemExit(
                f"{n} was not found.\n"
                "  Get HackGen from https://github.com/yuru7/HackGen/releases and install it,\n"
                f"  or put it directly in {FONT_DIR}.")
        shutil.copyfile(src, dest)
        print(f"  copied font: {n}")


def ensure_fonts():
    os.makedirs(FONT_DIR, exist_ok=True)
    _ensure_noto()
    _ensure_hackgen()


SHOTS = os.path.join(os.path.dirname(HERE), "docs", "img")
SHOTS_EN = os.path.join(SHOTS, "en")


def fig(name, width_mm, caption, st):
    path = None
    for d in (ASSETS, SHOTS_EN, SHOTS):
        if os.path.exists(os.path.join(d, name)):
            path = os.path.join(d, name)
            break
    if path is None:
        return [Paragraph(f"(Figure {name} is not included)", st.small)]
    from PIL import Image as PILImage
    with PILImage.open(path) as im:
        w, h = im.size
    w_pt = width_mm * mm
    img = Image(path, width=w_pt, height=w_pt * h / w)
    return [KeepTogether([img, Paragraph(caption, st.cap)])]


JA_WIN = " (Shown on Japanese Windows; on English Windows the same dialog appears in English.)"


# Bullets and numbered steps with a real hanging indent (the shared helpers are tuned for Japanese)
def bullets(items, st, marker="\u2022"):
    sty = ParagraphStyle("bul_en", parent=st.bullet, leftIndent=13,
                         firstLineIndent=0, bulletIndent=2, bulletFontName=JP)
    return [Paragraph(x, sty, bulletText=marker) for x in items]


def steps(items, st, start=1):
    """Numbered steps. Use start= to continue the numbering after a code box."""
    sty = ParagraphStyle("step_en", parent=st.step, leftIndent=18,
                         firstLineIndent=0, bulletIndent=0, bulletFontName=JPB)
    return [Paragraph(x, sty, bulletText=f"{i}.")
            for i, x in enumerate(items, start)]


# ------------------------------------------------------------------ pages ---
COVER_BAND = 118 * mm          # height of the dark band on the cover


def cover_page(canvas, doc):
    canvas.saveState()
    canvas.setFillColor(ACCENT)
    canvas.rect(0, PAGE_H - COVER_BAND, PAGE_W, COVER_BAND, stroke=0, fill=1)
    canvas.setFillColor(colors.HexColor("#2A6E9E"))
    canvas.circle(PAGE_W - 30 * mm, PAGE_H - 30 * mm, 17 * mm, stroke=0, fill=1)
    canvas.setFillColor(colors.white)
    for x, y, r in ((28, 34, 1.2), (58, 20, 0.8), (92, 42, 1.4), (124, 24, 0.7),
                    (150, 40, 1.0), (172, 18, 0.9), (16, 18, 0.7),
                    (44, 96, 0.9), (108, 104, 1.1), (168, 92, 0.8),
                    (78, 88, 0.7), (140, 110, 0.6)):
        canvas.circle(x * mm, PAGE_H - y * mm, r, stroke=0, fill=1)
    canvas.setFillColor(colors.HexColor("#9AA7B4"))
    canvas.setFont(JP, 8.5)
    canvas.drawCentredString(PAGE_W / 2, 14 * mm,
                             "zahyou \u2014 finds which way to move from an astronomical image to your target")
    canvas.restoreState()


class ManualDoc(BaseDocTemplate):
    """Tells the table of contents the page number of each heading it finds."""

    def afterFlowable(self, flowable):
        if isinstance(flowable, TocMark):
            # The cover counts as page 0, so match the visible page numbers
            self.notify("TOCEntry", (flowable.level, flowable.label,
                                     self.page - 1))


def body_page(canvas, doc):
    canvas.saveState()
    canvas.setStrokeColor(RULE)
    canvas.setLineWidth(0.5)
    canvas.line(MARGIN, PAGE_H - MARGIN + 5 * mm, PAGE_W - MARGIN,
                PAGE_H - MARGIN + 5 * mm)
    canvas.setFont(JP, 8)
    canvas.setFillColor(MUTED)
    canvas.drawString(MARGIN, PAGE_H - MARGIN + 7 * mm, TITLE)
    canvas.drawRightString(PAGE_W - MARGIN, 12 * mm, f"- {doc.page - 1} -")
    canvas.restoreState()


def build(out_path):
    ensure_fonts()
    ms.register_fonts()
    ms.use_english()
    st = S()

    doc = ManualDoc(out_path, pagesize=A4,
                    leftMargin=MARGIN, rightMargin=MARGIN,
                    topMargin=MARGIN, bottomMargin=18 * mm,
                    title=TITLE,
                    author="zahyou", subject="Installation and User Guide",
                    # The same script and fonts always give a byte-identical PDF (fixed creation date etc.)
                    invariant=1)
    frame = Frame(MARGIN, 18 * mm, CONTENT_W, PAGE_H - MARGIN - 18 * mm, id="body")
    doc.addPageTemplates([
        PageTemplate(id="cover", frames=[frame], onPage=cover_page),
        PageTemplate(id="body", frames=[frame], onPage=body_page),
    ])

    f = []          # flowables
    add = f.append
    ext = f.extend

    # ============================================================== cover ===
    add(Spacer(1, 22 * mm))
    add(Paragraph("Astronomical image analysis program", ms.ParagraphStyle(
        "ct", parent=st.subtitle, textColor=colors.HexColor("#BFD8EA"),
        fontSize=13)))
    add(Spacer(1, 4 * mm))
    add(Paragraph("zahyou", ms.ParagraphStyle(
        "cz", parent=st.title, textColor=colors.white, fontSize=46, leading=52)))
    add(Spacer(1, 6 * mm))
    add(Paragraph("Installation and User Guide", ms.ParagraphStyle(
        "cm", parent=st.subtitle, textColor=colors.HexColor("#CBE1F0"),
        fontSize=15)))
    add(Spacer(1, 36 * mm))          # white below this point
    add(Paragraph("From a photo of the stars you took, zahyou works out where the telescope "
                  "is pointing right now and tells you <b>which way, and how far, to move</b> "
                  "to reach your target.",
                  ms.ParagraphStyle("clead", parent=st.body, fontSize=11.5,
                                    leading=20, alignment=1)))
    add(Spacer(1, 5 * mm))
    add(Paragraph("There is no need to compare the photo with a star chart.<br/>"
                  "It works even in the mountains with no internet.",
                  ms.ParagraphStyle("clead2", parent=st.body, fontSize=10,
                                    leading=17, alignment=1, textColor=MUTED)))
    add(Spacer(1, 10 * mm))
    # exe size and startup time were re-measured with the v13 exe (docs/release-v7.md section 2)
    ext(table([
        ["What changed in v4 (zahyou v13)", ""],
        ["Offline analysis", "zahyou solves with its built-in engine. "
         "<b>Neither WSL nor astrometry.net is needed</b> (only the index files). "
         "v8 made it harder to get a wrong solution that matches only a few stars."],
        ["Analysis speed", "0.1 to 0.4 seconds per image offline "
         "(real images of 0.5 to 4 megapixels, measured with a development exe of v7; v8 and later are faster. "
         "The WSL-based v6 took about 4 seconds)."],
        ["exe", "About 14 MB; the window appears in about 1 second (v6: 102 MB, about 4 seconds)"],
        ["Supported field of view", "4′ to 2000′ (focal lengths up to about 4800 mm; same as v6)"],
        ["Version", "v13. The window and the log can now be switched to English "
         "(the drop-down in the bottom bar, 2.5), and this English manual was added. "
         "Since v12, if you install the crossmatch table (optional, 2.4), you can look up "
         "HIP, TYC, UCAC4, SAO, XZ and ZC catalog numbers without going online, "
         "and you can specify the target by an IAU proper star name (such as Vega). "
         "From v6 to v12, \"Check for updates\" then \"Update\" on the [Help] tab swaps in the new version (7.1)."],
    ], st, widths=[42 * mm, CONTENT_W - 42 * mm]))
    add(Spacer(1, 8 * mm))
    add(Paragraph(f"{VERSION}  |  {DATE}", ms.ParagraphStyle(
        "cver", parent=st.small, alignment=1, fontSize=9.5)))
    add(NextPageTemplate("body"))
    add(PageBreak())

    # ============================================================== contents ===
    ext(h1("Contents", st, toc=False))
    toc = TableOfContents()
    toc.levelStyles = [
        ms.ParagraphStyle("toc0", fontName=JPB, fontSize=10.5, leading=19,
                          textColor=INK, wordWrap=None),
        ms.ParagraphStyle("toc1", fontName=JP, fontSize=9.2, leading=15,
                          textColor=ms.colors.HexColor("#3A424E"),
                          leftIndent=14, wordWrap=None),
    ]
    toc.dotsMinLevel = 0
    add(toc)
    add(PageBreak())

    # =========================================================== 1. overview ===
    ext(h1("What zahyou can do", st, "1"))
    add(Paragraph(
        "Load an astronomical photo (FITS / JPEG / PNG and others) and zahyou works out "
        "<b>where in the sky the photo was taken</b> from the pattern of the stars in it. "
        "It then shows with an arrow which way your target lies in the picture and gives, "
        "in numbers, <b>how many arcminutes to move in right ascension and in declination</b>.", st.body))
    add(Paragraph(
        "You do not have to compare the photo with a star chart and guess "
        "\"that is probably this star\". Even someone using a telescope for the first time "
        "can bring the target into the field just by moving the hand controller "
        "the way the arrows point. It is also useful when preparation time is short, "
        "for example for an event that starts right after sunset.", st.body))

    ext(h2("Features", st, "1.1"))
    ext(bullets([
        "<b>Hybrid analysis</b> - when you are connected to the internet, it uses the "
        "Astrometry.net server (an API key is already built in; see 2.3). "
        "When you are not, it solves entirely on your own PC. Switching is automatic. "
        "The analysis engine that runs on your PC is part of zahyou, "
        "so you do not need to install any other software.",
        "<b>Fully offline</b> - it works even on a mountain top with no signal.",
        "<b>The amount to move comes out as numbers</b> - for example \"0.92 arcminutes east, "
        "1.3 arcminutes north\": the movement along the axes of an equatorial mount, directly.",
        "<b>Any image will do</b> - color or monochrome, a single frame cut out of a video, "
        "even with a date and time burned in. You do not have to enter the focal length.",
        "<b>It reads star charts too</b> - a star chart with black stars on a white background "
        "(such as those drawn by Occult) has the brightness reversed; zahyou recognizes this and "
        "inverts it automatically before solving. A photo and a chart can be matched in the same way.",
    ], st))

    ext(h2("Desktop app and notebook", st, "1.2"))
    add(Paragraph("<b>The desktop app (zahyou.exe) is the way to use zahyou, and it is what this "
                  "manual covers.</b> zahyou also comes as a Jupyter notebook version, which solves "
                  "the same way, but it is documented in Japanese only and is not described here.",
                  st.body))

    ext(fig("app-original.png", 150, "Figure 1  An image in the same orientation as it was shot. "
            "The light-blue x marks the center of the image, the yellow circle is the target, "
            "and the red arrow shows which way to move.", st))
    ext(fig("app-northup.png", 132, "Figure 2  The image realigned with north up and east left. "
            "This matches the axes of an equatorial mount, so some people find it easier to use.", st))

    add(PageBreak())

    # =================================================== 2. desktop app ===
    ext(h1("Using the desktop app (zahyou.exe)", st, "2"))
    add(Paragraph("<b>Just download zahyou.exe and double-click it.</b> "
                  "No Python, no VS Code and no installer. "
                  "It is a single file (about 14 MB).", st.body))

    ext(h2("Download and start", st, "2.1"))
    ext(steps([
        "Download <b>zahyou.exe</b> from GitHub Releases (Appendix B). "
        "Put it anywhere you like (on the desktop, on a USB stick).",
        "<b>Windows will stop you a few times during the download.</b> "
        "How to get past each warning is described one by one in 2.2.",
        "Double-click it. The window appears in about a second.",
    ], st))

    ext(h2("Warnings you will see, and how to get past them", st, "2.2"))
    add(Paragraph("zahyou is <b>not signed by a publisher (it has no code-signing certificate)</b>. "
                  "Certificates cost money every year, and software distributed by individuals "
                  "often has none.", st.body))
    add(Paragraph("Windows treats a file that is \"not yet widely downloaded\" as unfamiliar, "
                  "so <b>you can be stopped up to 4 times between downloading and starting it</b>. "
                  "That does not mean anyone inspected the contents and judged them dangerous. "
                  "We go through them in order. "
                  "<b>On the PC where the program was made, none of these appear</b>, "
                  "so this is a kind of warning that the person distributing it hardly notices.", st.body))
    add(Paragraph("The dialogs below were captured on Japanese Windows with Microsoft Edge. "
                  "On English Windows the wording is in English, and it can differ a little "
                  "between Edge versions.", st.small))

    add(Paragraph("Warning 1: the browser asks what to do with zahyou.exe - choose Save", st.h3))
    ext(fig("dl-1-save.png", 96,
            "Figure 3  Press Save, the rightmost button." + JA_WIN, st))

    add(Paragraph("Warning 2: \"zahyou.exe isn't commonly downloaded\" - \"...\" then Keep", st.h3))
    add(Paragraph("Press the <b>\"...\"</b> (more actions) button to the right of the trash can, "
                  "and choose <b>Keep</b> from the menu.", st.body))
    ext(fig("dl-2-keep.png", 88,
            "Figure 4  Press \"...\", then Keep in the menu." + JA_WIN, st))

    add(Paragraph("Warning 3: \"Make sure you trust zahyou.exe before you open it\" "
                  "- the arrow next to Delete, then Keep", st.h3))
    add(Paragraph("<b>Keep is hidden inside the Delete button.</b> "
                  "Press the <b>down arrow</b> to the right of Delete to show it. "
                  "Only after you press it is the file really kept. "
                  "Some versions of Edge then ask once more; choose <b>Keep anyway</b>.",
                  st.body))
    ext(fig("dl-3-trust.png", 80,
            "Figure 5  Keep, from the arrow next to Delete." + JA_WIN, st))
    ext(callout("If you cannot find zahyou.exe, you are stuck here", [
        "Until you have pressed through warnings 1 to 3, the folder only holds a "
        "half-finished file with a name like <b>\"Unconfirmed 841468.crdownload\"</b>, "
        "and <b>the exe is never completed</b>.",
        "In that case, download it again and press through warnings 1 to 3.",
    ], st))

    add(Paragraph("Warning 4: download complete - Open file", st.h3))
    ext(fig("dl-4-open.png", 100,
            "Figure 6  Once you get here, all that is left is to open it." + JA_WIN, st))

    add(Paragraph("Warning 5: the blue \"Windows protected your PC\" "
                  "- More info - Run anyway", st.h3))
    add(Paragraph("<b>At first there is no \"Run anyway\" button.</b> "
                  "Press \"More info\" and it appears. "
                  "After that it starts, and the warning does not appear again.", st.body))
    ext(fig("run-1-smartscreen.png", 120,
            "Figure 7  \"More info\" then \"Run anyway\". This figure is a reproduction."
            + JA_WIN, st))

    add(Paragraph("When the gray \"Smart App Control\" dialog appears", st.h3))
    add(Paragraph("<b>This is the one you cannot get past with \"Run anyway\".</b> "
                  "The dialog has only an OK button and an option to get apps from the "
                  "Microsoft Store; there is no way to allow the app on the spot. "
                  "That is because Smart App Control blocks unsigned apps across the board. "
                  "It can be turned on on a PC where Windows 11 was newly installed.",
                  st.body))
    ext(fig("run-2-smart-app-control.png", 120,
            "Figure 8  There is no button to let it through. This figure is a reproduction."
            + JA_WIN, st))
    add(Paragraph("To run zahyou.exe on that PC, turn the feature off: "
                  "Windows Security - \"App &amp; browser control\" - "
                  "\"Smart App Control settings\" - <b>Off</b>. "
                  "The price is that one layer of protection for the whole PC is gone.", st.body))
    ext(callout("What to know before turning it off", [
        "Smart App Control is built so that <b>once turned off, it is hard to turn back on</b>. "
        "It originally could only be restored by reinstalling Windows, but with recent updates "
        "installed it can sometimes be restored without reinstalling.",
        "It is a mechanism that <b>blocks all unsigned software</b>, so turning it off also "
        "stops protecting you from software other than zahyou. This is a decision for "
        "the person using the PC. If you cannot decide, do not use the exe on that PC "
        "(the Jupyter notebook version does not use the exe, but it is documented in Japanese only; see 1.2).",
    ], st))

    add(Paragraph("Other things to know", st.h3))
    ext(bullets([
        "<b>Antivirus software may flag it by mistake</b> "
        "(because it is an unsigned exe that is not yet widely distributed). "
        "If that happens, add zahyou.exe to the exclusions of your antivirus software.",
        "<b>If you want to check that the file is genuine</b>, compare the SHA256 listed in "
        "SHA256SUMS.txt, attached to GitHub Releases (Appendix B), with that of your file. "
        "<b>You can use the app without checking.</b> This is extra information for those who are curious. "
        "In PowerShell, type the following.",
    ], st))
    ext(code_block([
        "Get-FileHash .\\zahyou.exe -Algorithm SHA256",
    ], st))

    add(Paragraph("How to swap in a newer version, and how to remove zahyou, "
                  "are described in <b>chapter 7</b>.", st.small))

    ext(h2("How to use it - just four steps", st, "2.3"))
    ext(steps([
        "On the <b>[Analyze]</b> tab, press \"Browse...\" and choose an astronomical image "
        "(you can also drag it into the window).",
        "Specify the target: either a <b>star name</b> (UCAC4 660-021020, HIP 91262, Vega, etc.) "
        "or <b>RA / Dec</b>.",
        "Press <b>\"Run analysis\"</b>.",
        "The <b>three numbers</b> shown at the top of the window are the answer. "
        "They tell you how many arcminutes to move in right ascension and in declination.",
    ], st))
    ext(fig("app-analyze.png", 150,
            "Figure 9  Just after an analysis finished. All you normally touch is "
            "the left column and \"Run analysis\".", st))
    add(Paragraph("If you have internet, this is all you need (an API key for online analysis "
                  "is already built in; see the end of this section). Where there is no signal, "
                  "download the index files (2.4) beforehand and it works the same way. "
                  "Your settings (target, focal length, colors, and so on) are kept "
                  "for the next time you open the app.", st.body))
    add(Paragraph("A star name is looked up online and its coordinates are remembered "
                  "(a name you have looked up once can be used offline from then on). "
                  "<b>If you install the crossmatch table (2.4), catalog numbers of HIP, TYC, UCAC4, SAO, XZ and ZC "
                  "can be looked up without internet even the first time</b> "
                  "(the forms used in Occult's lunar occultation predictions also work: "
                  "R1234 = ZC, S98765 = SAO, X12345 = XZ). "
                  "The proper names of stars approved by the IAU (675 of them, such as Sirius and Vega) "
                  "work even without the table or the internet. "
                  "Enter proper names in English spelling.",
                  st.small))

    add(Paragraph("Reading the numbers", st.h3))
    ext(fig("app-numbers.png", 150,
            "Figure 10  These three are the answer. The thin line below shows the "
            "coordinates of the image center, the pixel scale, the field of view and the time taken.", st))
    add(Paragraph("This means: from the point the telescope is pointing at now (the image center) "
                  "to the target, move <b>0.916′ east in right ascension and 1.305′ north in declination</b>. "
                  "The leftmost value (the distance) is the actual offset, combining those two.", st.body))
    add(Paragraph("Figures 9 and 10 were taken with no internet connection, and \"0.1 s\" is the "
                  "time for solving offline. When you are online, the time grows by the time "
                  "to look the star name up again and to try the online analysis first.", st.small))

    add(Paragraph("Two figures are shown", st.h3))
    add(Paragraph("<b>\"Original\"</b> keeps the orientation as shot, and "
                  "<b>\"North up\"</b> is realigned with north up and east left. "
                  "It matches the axis movements of an equatorial mount, so some people find it easier to read. "
                  "<b>The first time you use it, \"Original\"</b> opens; "
                  "if you switch, <b>the next time it opens with the view you chose</b>.", st.body))
    ext(fig("app-northup.png", 118,
            "Figure 11  Switched to \"North up\". The light-blue x is the image center, "
            "the yellow circle is the target, and the red arrow shows which way to move.", st))
    add(Paragraph("The buttons under the figure let you zoom in to check star positions "
                  "and save the figure as a PNG.", st.body))
    ext(fig("app-toolbar.png", 100,
            "Figure 12  The buttons under the figure.", st))
    add(Paragraph("Zoom the figure with the mouse wheel and pan by dragging. "
                  "\"Fit\" returns to the full view.", st.small))

    add(Paragraph("When you are online (online analysis)", st.h3))
    add(Paragraph("If \"Method\" in the left column is <b>\"Auto\"</b> (the default) and you have internet, "
                  "zahyou first queries nova.astrometry.net, and if that fails it solves inside zahyou. "
                  "The <b>API key</b> used for the query is in the <b>\"API key\" field</b> "
                  "under \"Time limit\" in the left column "
                  "(if the window is small, scroll the left column down to see it). "
                  "<b>It starts with the author's key (the default), so you can use it as is.</b> "
                  "To use your own key (you can see it on your own page after registering at "
                  "nova.astrometry.net), paste it into the field.", st.body))
    ext(fig("app-apikey.png", 70,
            "Figure 12-2  The API key field. The contents are masked; \"Show\" reveals them "
            "and \"Reset\" restores the default key.", st))
    ext(bullets([
        "The key is stored in the settings (%LOCALAPPDATA%\\zahyou\\gui.json).",
        "<b>If you empty the field, zahyou does not query nova.astrometry.net even when you are online, "
        "and solves offline from the start</b> (\"Online only\" cannot start when the field is empty).",
    ], st))
    # Decision of 2026-10-16: images may be sent without asking; instead say what is sent and how to stop it
    add(Paragraph("What is sent to nova.astrometry.net", st.h3))
    add(Paragraph("When Method is \"Auto\" or \"Online only\", the API key field has a key, and you are online, "
                  "the following is sent <b>without asking first</b>.", st.body))
    ext(steps([
        "First, the <b>detected star positions</b> (a list of coordinates in the image) and the image size. "
        "If the direction of the target or the pixel scale is known, "
        "hints for the search range are sent too.",
        "If the star positions alone do not solve it, <b>the image file itself</b> (with its file name). "
        "If not a single star could be detected, step 1 is skipped and the image file is sent from the start.",
    ], st))
    # Found 2026-10-19: the v6 exe did not send image files (the bundled astroquery 0.4.10 counts stars itself when photutils is present)
    add(Paragraph("Not asking before sending is the same as in v6, but <b>the exe sends the image file "
                  "only from v7 on</b>. In step 2, the v6 exe did not send the image file; it counted the stars "
                  "in the image again and sent those positions once more. "
                  "This was because the bundled astroquery behaves that way when photutils is present, "
                  "and online analysis failed at this point for images other than FITS. "
                  "Only the v6 notebook version, run without photutils, sent image files.", st.body))
    # Third decision of 2026-10-16: send with the not-public flag (publicly_visible = n), and say it can still be seen
    add(Paragraph("From v7, both 1 and 2 are sent with the \"not public\" flag (publicly_visible = n). "
                  "<b>Even so, what you send to nova.astrometry.net may be seen by third parties.</b> "
                  "We actually sent an image on 2026-10-18 and checked as a third party who is not logged in: "
                  "it did not appear on nova's front page, in the image listings or on the detail page, "
                  "but the search page and user pages showed the time sent, the number of items and "
                  "the account name of the API key's owner, and anyone who knows the job number could see, "
                  "through the API and similar routes, the solved position and orientation, the coordinates "
                  "of the stars sent and a picture of the stars drawn as dots. "
                  "When the star positions alone are enough, the photo itself is not sent.", st.body))
    ext(callout("If you do not want to send anything", [
        "Set \"Method\" to <b>\"Offline only\"</b>, or <b>empty the API key field</b>.",
        "Either way, the analysis runs only inside zahyou, and neither the star positions nor the image "
        "are sent to nova.astrometry.net (you need the index files; see 2.4).",
    ], st, kind="note"))

    ext(h2("Using it without internet - the [Setup] tab", st, "2.4"))
    add(Paragraph("<b>Just press \"Set up everything\".</b> "
                  "It downloads the missing index files (the recommended scales) and "
                  "verifies each one (that it is not cut off). "
                  "If you stop partway, pressing it again resumes the download.", st.body))
    add(Paragraph("The analysis engine is part of zahyou, so "
                  "<b>all you need is the index files</b> "
                  "(up to v6, this is where WSL and astrometry.net were also installed). "
                  "The table has four rows: \"Index files\", \"Check\", \"Overall\" and the optional \"Crossmatch table\". "
                  "You are done when \"Overall\" says <b>\"Offline analysis is available\"</b> "
                  "(it is complete even without the crossmatch table). "
                  "\"Check status\" recounts the files in the folder and verifies them again.",
                  st.body))
    ext(fig("app-prepare.png", 150,
            "Figure 13  Setup is done. When the top three are OK, "
            "it can solve even where there is no internet. The box at the upper right is for the crossmatch table.", st))

    # Keep the heading together with the figure so it is not stranded at the bottom of a page
    add(KeepTogether([Paragraph("Choosing index files - two buttons", st.h3)]
                     + fig("app-index.png", 82,
                           "Figure 14  The index files box. The upper button is the recommended set; "
                           "the lower one narrows it down from the focal length. "
                           "Scales you already have are marked \"Installed\".", st)))
    ext(table([
        ["Button", "What it installs", "When to use it"],
        ["<b>Download the recommended set</b>",
         "Everything for fields of view of <b>4′ and larger</b><br/>(18 scales, about 9.5 GB)",
         "<b>You do not know your equipment's numbers</b><br/>You can press it without entering anything"],
        ["<b>Select needed scales</b>",
         "Only the scales needed for that field of view<br/>(sometimes just a few hundred MB)",
         "You know the focal length and the sensor width<br/>You want to save disk space"],
    ], st, widths=[44 * mm, 46 * mm, CONTENT_W - 90 * mm]))
    add(Paragraph("Either way, <b>scales you already have are not downloaded again</b>. "
                  "You can also check which scales you need with the table in 4.2.", st.small))
    ext(callout("The recommended set falls short only when the field of view is narrower than 4′", [
        "<b>It is enough for ordinary telescopes.</b> With a 1/1.8-inch camera, "
        "focal lengths up to 4000 mm still give a field of 4′ or more.",
        "The only things left out are <b>the two scales index-5200 and 5201 (fields of 2′ to 4′)</b>, "
        "which together come to <b>24.6 GB</b>. Leaving them out is why the set stays at 9.5 GB. "
        "If you cut out a small part of the frame for occultation observing, "
        "see 4.2 and add these two scales by hand.",
    ], st, kind="note"))
    ext(callout("If you crop the frame, choose the image first and then press the button", [
        "For \"Select needed scales\", if you choose an image on the [Analyze] tab first, "
        "<b>it reads the width and height of that image</b> and selects scales that include the short side. "
        "If you have trimmed the height for occultation observing, you need this, or the scales will not be enough "
        "(the reason is in 4.1).",
        "The recommended set does not look at the image. It installs everything for 4′ and larger, "
        "so it is enough even for cropped frames.",
    ], st))
    # Keep the heading together with the next paragraph
    add(KeepTogether([Paragraph("Crossmatch table (optional)", st.h3),
                      Paragraph("Press <b>\"Download the crossmatch table\"</b> (about 2.1 GB) at the upper right "
                                "and it goes into the same folder as the index files "
                                "(the file gaia-dr4-g16.zgaia). "
                                "If you stop partway, pressing it again resumes the download, "
                                "and when it finishes the contents are verified (SHA256). "
                                "<b>You can analyze as before without it.</b>", st.body)]))
    ext(bullets([
        "With it, you can <b>look up star positions without internet</b> from HIP, TYC, UCAC4, SAO, XZ and ZC catalog numbers (in under 1 ms).",
        "Positions come from Gaia DR4 (epoch J2017.5), then Gaia DR3 if not there, and from the original catalog for stars not in Gaia.",
        "Other names (such as HD) are looked up online, and then the position is refined using the Gaia stars in this table down to G 16 mag.",
        "The table is distributed under CC BY-NC 3.0 IGO (non-commercial) (Appendix B).",
    ], st))
    ext(h2("Using it in the dark", st, "2.5"))
    add(Paragraph("Press <b>\"Dark\" at the lower right</b> (the button with the moon icon) "
                  "and the window, the title bar and the inside of the figures all turn dark. "
                  "It does not dazzle you during observing. Press it again to switch back.", st.body))
    add(Paragraph("This color scheme is kept for the next time you open the app. "
                  "You do not have to press it again after you arrive at your site.", st.small))
    add(Paragraph("The drop-down just to its left switches the <b>language of the window</b> "
                  "(日本語 / English; from v13). The text and the log change at once, and the app opens in the "
                  "same language next time. The analysis results do not depend on the language.", st.small))
    ext(fig("app-dark.png", 150,
            "Figure 15  The dark color scheme. Even the inside of the figures turns dark.", st))

    ext(h2("When you do not know the target - fully blind", st, "2.6"))
    add(Paragraph("If you choose <b>\"None (fully blind)\"</b> for the target, "
                  "zahyou does not decide on a target and finds <b>only where this image is pointing</b>. "
                  "No arrow is shown.", st.body))
    ext(fig("app-target.png", 62,
            "Figure 16  The Target box. Fully blind is at the bottom.", st))
    add(Paragraph("The three numbers at the top change to <b>RA, Dec and the pixel scale "
                  "of the image center</b>. When you cannot tell whether the target is outside "
                  "the frame, check the pointing with this first.", st.body))
    ext(fig("app-blind-numbers.png", 150,
            "Figure 17  The three numbers when fully blind. "
            "They differ from the ones shown when a target is specified.", st))
    add(Paragraph("Once you have the pixel scale, you can work back to the focal length "
                  "(the formula is in 4.1). This also helps when you do not know your equipment's numbers.",
                  st.small))

    ext(callout("That is the end of chapter 2 for exe users", [
        "<b>Chapter 3</b> gives a guide to the computer you need. "
        "Read <b>chapter 4 (field of view and index files)</b> next: "
        "it tells you which scales to install for offline analysis. "
        "If it does not work, see <b>chapter 6</b>; "
        "swapping in a new version and uninstalling are in <b>chapter 7</b>.",
    ], st, kind="note"))

    add(PageBreak())

    # =========================================================== 3. requirements ===
    ext(h1("What you need", st, "3"))
    add(Paragraph("<b>We assume a laptop running Windows 11 with at least 8 GB of RAM.</b> "
                  "What the desktop app (exe) needs is as follows.", st.body))
    ext(table([
        ["", "What you need"],
        ["OS", "Windows 11 (<b>x64</b>). Not checked on Windows 10"],
        ["Memory", "8 GB or more (16 GB recommended). zahyou alone uses about 0.5 GB while showing a "
         "24-megapixel image, so 8 GB should be enough (measurements in 3.1)"],
        ["Disk", "zahyou.exe, about 14 MB, plus the index files "
         "(1.2 GB for the basic set; 9.1 GB if you go down to 4′; see 3.3)"],
        ["Graphics", "<b>DirectX 12</b> (default). It draws with the GPU that the primary display is connected to "
         "(normally the integrated GPU on a laptop). If that cannot open, it switches automatically "
         "to OpenGL, and if that also fails, to software rendering (WARP)"],
        ["Window size", "The window can be shrunk down to 1000 x 660"],
        ["Internet", "For offline analysis only, just when you download the index files"],
    ], st, widths=[30 * mm, CONTENT_W - 30 * mm]))
    ext(callout("Checked on two PCs", [
        "We confirmed that v7 runs smoothly on a <b>laptop (Core i7-1360P, 16 GB RAM, 1 TB SSD)</b>.",
        "All the numbers in this manual were measured on a <b>Core Ultra 7 265K (20 threads), Windows 11</b> "
        "desktop PC (v8 to v13 were also checked on this PC. Unless noted otherwise, analysis times and memory "
        "were measured with a development exe of v7 (2026-10-16; the analysis itself is the same as v7). "
        "We checked drawing with both an NVIDIA GeForce RTX 3060 and the integrated Intel Graphics.) "
        "Switching of the drawing method (DirectX 12 - OpenGL - software rendering) "
        "was checked by deliberately making each one fail to open.",
        "<b>We have not yet checked on a PC with 8 GB of RAM.</b> "
        "\"16 GB recommended\" for memory is based on the laptop we checked.",
        "If none of the drawing methods can open, the reason is shown in a message box (chapter 6).",
    ], st, kind="note"))
    add(Paragraph("You can also choose the drawing method by hand. Add one of the following after "
                  "zahyou.exe when you start it (for example in the target of a shortcut).", st.body))
    ext(table([
        ["Option", "Drawing method"],
        ["--glow", "Draw with OpenGL (no other method is tried even if it cannot open)"],
        ["--dx12", "Draw with DirectX 12 (same as above)"],
        ["--gpu low / --gpu high", "DirectX 12, using the integrated / the discrete GPU first"],
        ["--gpu warp", "DirectX 12 software rendering (does not use the GPU; slow)"],
    ], st, widths=[46 * mm, CONTENT_W - 46 * mm], align=["id", None]))

    ext(callout("Not built for Windows on ARM", [
        "zahyou.exe is an <b>x64</b> exe. "
        "We have not checked how it behaves on ARM machines such as Snapdragon X.",
    ], st))

    # Keep the heading with the table so it is not stranded at the bottom of a page
    add(KeepTogether(h2("Memory and drawing (measured)", st, "3.1") + [
        Paragraph("Memory used by zahyou alone (private) and the working set (total). "
                  "We opened a synthetic FITS and zoomed and panned the figure, "
                  "and took the median of 3 runs "
                  "(NVIDIA GeForce RTX 3060; values measured with a development exe of v7 "
                  "(2026-10-16; the analysis itself is the same as v7)).", st.small)] + table([
        ["", "DirectX 12 (default)", "OpenGL"],
        ["Just showing the window (3 s after start)", "248 / 175 MB", "131 / 128 MB"],
        ["Showing a figure of 24 megapixels (6000 x 4000)", "529 / 324 MB", "457 / 310 MB"],
        ["Showing a figure of 61 megapixels (9504 x 6336)", "906 / 549 MB", "826 / 493 MB"],
    ], st, widths=[76 * mm, 46 * mm, CONTENT_W - 122 * mm], align=[None, "c", "c"])))
    ext(bullets([
        "The peak private memory at the moment a 61-megapixel image is loaded was 1,289 to 1,458 MB (DirectX 12).",
        "Drawing with the integrated GPU (Intel Graphics) puts the picture being drawn in RAM, "
        "so the working set is larger (948 MB while showing 61 megapixels).",
        "The interval between frames while zooming and panning the figure was, at the median, "
        "one screen refresh (13.3 ms at 75 Hz) "
        "(for 24 and 61 megapixels, with DirectX 12, OpenGL and the integrated GPU alike).",
        "In v8, the peak private memory during loading, preprocessing, star detection and preparing the image "
        "for the screen for a 24-megapixel image fell from 583 MB to 430 to 491 MB "
        "(this excludes the analysis and figure-making stages; section 13.4 of docs/rust-port.md. "
        "The metric differs from the table above).",
        "Memory for the analysis itself (compared with the Python engine) is in section 7.3 of docs/rust-port.md "
        "(values from before the drawing method took its present form).",
    ], st))

    ext(h2("How long an analysis takes (measured)", st, "3.2"))
    add(Paragraph("Time from loading the image to the figure. No focal length or hint was given, "
                  "and all the index files from 4′ to 2000′ (253 files) were in place. "
                  "The exe column shows values measured with a development exe of v7 "
                  "(2026-10-16; the analysis itself is the same as v7); "
                  "they have not been re-measured with the v8 to v13 exe.",
                  st.small))
    ext(table([
        ["Image", "exe (v7)"],
        ["One frame of a 968 x 548 video, with a target", "0.12 s"],
        ["Same, no target", "0.09 s"],
        ["1608 x 1104 16-bit FITS, no target", "0.11 s"],
        ["2015 x 1001 star chart (PNG), no target", "0.31 s"],
        ["2704 x 1536 comet FITS, no target", "0.36 s"],
        ["24 megapixels (6000 x 4000, synthetic), with a target", "1.12 s"],
        ["Same, no target", "1.07 s"],
        ["Mistyped focal length (2500 mm entered, actually 818 mm)", "26.3 s"],
    ], st, widths=[CONTENT_W - 28 * mm, 28 * mm], align=[None, "c"]))
    add(Paragraph("v8 and later are faster than this (for the whole process excluding matching of 24 megapixels, "
                  "0.95 s to 0.73 s; for matching in hard cases, 1.5 to 1.6 times faster. "
                  "The measurement method is in section 13.4 of docs/rust-port.md, "
                  "and the metric differs from the table above). "
                  "v11 adds the time to run a median filter and detect stars again before solving "
                  "(about 0.03 s for 2 megapixels, about 0.3 s for 24 megapixels).", st.body))
    # Startup time measured with the v13 exe on 2026-12-19 (--first-frame, 3 runs each); same as the README
    add(Paragraph("Startup to the first draw was <b>0.38 to 0.42 seconds</b> (DirectX 12, 3 runs) and "
                  "0.26 to 0.33 seconds (OpenGL, 3 runs; both with the v13 exe) "
                  "(v6 took about 4 seconds until the window appeared). "
                  "It varies from day to day with the state of the PC (the v12 record was 0.41 to 0.42 s and "
                  "0.69 to 0.74 s). "
                  "Re-measuring the analysis time with the beta version showed no difference. "
                  "An image that cannot be solved is searched until the analysis time limit (default 300 s) "
                  "and then stops (the overrun was within 0.006 s). "
                  "Pressing \"Stop\" during an analysis stopped it in 0.03 s.", st.body))
    add(Paragraph("We have not measured with different numbers of CPU cores.", st.small))

    add(KeepTogether(h2("Disk breakdown", st, "3.3") + table([
        ["What it is for", "Size", "When you need it"],
        ["zahyou.exe", "about 14 MB", "Always"],
        ["Settings and memory", "a few KB", "Always"],
        ["Index files, basic set (11′ to 2000′)", "1.2 GB", "For offline analysis"],
        ["+ down to 4′ (5204 / 5203 / 5202)", "9.1 GB in total", "Long focal lengths, cropped frames"],
        ["+ down to 2′ (5201 / 5200)", "34 GB in total", "Even narrower fields"],
    ], st, widths=[66 * mm, 32 * mm, CONTENT_W - 98 * mm],
        align=[None, "c", None])))
    add(Paragraph("<b>The narrower the field, the heavier it gets.</b> Of the 9.1 GB, 7.0 GB is "
                  "index-5202 and 5203 (4′ to 8′). "
                  "If you do not need down to 4′, the size drops by an order of magnitude.", st.body))
    add(Paragraph("The v6 exe unpacked 232 MB into a temporary folder on every start, "
                  "but the exe from v7 on runs as it is without unpacking. "
                  "When you install from the [Setup] tab of the desktop app, "
                  "the needed files are downloaded directly, so <b>you do not need room for a zip</b>. "
                  "When you install from the zip on the distribution page, "
                  "you need twice the space free temporarily while unpacking.", st.small))

    add(PageBreak())

    # ==================================== 4. field of view and index files ===
    ext(h1("Field of view and index files (focal length cheat sheet)", st, "4"))
    add(Paragraph("Index files are <b>divided into scales by field of view</b>. "
                  "If there is no scale that fits your field of view, "
                  "it will not solve however long you wait.", st.body))

    ext(h2("The scale you need is decided by the shorter side", st, "4.1"))
    add(Paragraph("The program matches the shapes of quadrilaterals made by stars against a star chart, "
                  "but those quadrilaterals <b>can only be made up to a size that fits the shorter side</b>. "
                  "So the scale you need is decided not by the width but by the <b>short side</b>. "
                  "<b>This is the same for ordinary, uncropped images.</b>", st.body))
    add(Paragraph("The field of view comes from the following formulas.", st.body))
    ext(code_block([
        "pixel scale [\"/px]   = 206.265 x pixel size [um] / focal length [mm]",
        "field of view [']    = image width [px] x pixel scale [\"/px] / 60",
        "short side field [']  = image height [px] x pixel scale [\"/px] / 60",
    ], st))
    ext(callout("* A real example (with v6) - looking at the width alone is not enough", [
        "With a 968 x 548 pixel image (an ordinary 16:9) at a focal length of 818 mm, "
        "the width is 23.6′, so index-4107 (22′ to 30′) should have been enough. "
        "But <b>it did not solve even after 120 seconds</b>.",
        "The short side is <b>13.4′</b>. <b>After adding index-5205 (11′ to 16′) it solved in 10 seconds.</b> "
        "Even for ordinary, uncropped images, the short side decides it.",
        "If you trim the readout area (especially the <b>height</b>) in occultation observing "
        "to reduce rolling-shutter effects or to avoid dropped frames, the gap grows. "
        "Cropped to 1936 x 400 pixels, the width is 24′ but the height is <b>5.0′</b>, "
        "so you need down to index-5202 (4′ to 5.6′).",
        "On the [Setup] tab of the desktop app, if you choose an image on the [Analyze] tab first, "
        "<b>it reads the width and height of that image and selects scales that include the short side</b>.",
    ], st))

    ext(h2("Focal length cheat sheet", st, "4.2"))
    add(Paragraph("The table below is a guide worked out from the <b>field of view of the short side "
                  "(1096 pixels)</b> for a ZWO ASI290MM (1936 x 1096 pixels, 2.9 µm pixels). "
                  "Binning does not change the field of view.", st.small))
    ext(table([
        ["Index file", "Field of view covered", "Focal length for the full ASI290MM frame", "Size"],
        ["index-4107 to 4119", "22′ to 2000′", "up to 500 mm", "364 MB"],
        ["index-5206", "16′ to 22′", "500 to 680 mm", "308 MB"],
        ["index-5205", "11′ to 16′", "680 to 990 mm", "615 MB"],
        ["index-5204", "8′ to 11′", "990 to 1360 mm", "1.2 GB"],
        ["index-5203", "5.6′ to 8′", "1360 to 1950 mm", "2.3 GB"],
        ["index-5202", "4′ to 5.6′", "1950 to 2730 mm", "4.9 GB"],
        ["index-5201", "2.8′ to 4′", "2730 to 3900 mm", "9.3 GB"],
        ["index-5200", "2′ to 2.8′", "3900 to 5450 mm", "15.9 GB"],
    ], st, widths=[36 * mm, 32 * mm, 56 * mm, CONTENT_W - 124 * mm],
        align=[None, "c", "c", "c"]))
    add(Paragraph("The top 3 scales (4107 to 4119 / 5206 / 5205) are in the basic set "
                  "<b>AstrometryData.zip</b>. "
                  "If you use a longer focal length, or crop the frame so that the short side is narrow, "
                  "add what you need from the lower five. "
                  "If in doubt, <b>include one scale on either side of the one for your short-side field</b> "
                  "to be safe (\"Select needed scales\" in the desktop app does exactly that).", st.body))
    ext(callout("If you want to skip reading the table - everything except the bottom 2 scales", [
        "<b>\"Download the recommended set\"</b> in the desktop app installs "
        "<b>everything in this table down to index-5202</b> (18 scales, about 9.5 GB). "
        "You can press it without entering the focal length or the sensor width.",
        "What is not installed is <b>only the bottom 2 scales (5201 / 5200)</b>, "
        "which take up <b>24.6 GB</b> between them. "
        "<b>With an ASI290MM, when the focal length exceeds 2730 mm</b>, or when you have trimmed "
        "the height so much that the short side is under 4′, "
        "add these 2 scales by hand using the checkboxes on the [Setup] tab.",
    ], st, kind="note"))

    ext(h2("If it still does not solve", st, "4.3"))
    ext(callout("If the field of view does not match, the program tells you", [
        "When an analysis fails, the screen shows the fields of view your index files support "
        "and the file names of the scales that are missing. Add them as shown.",
        "Fields narrower than 2′ (over 9600 mm on an ASI290MM) are not distributed. "
        "Use a focal reducer to widen the field (binning does not change the field of view).",
    ], st, kind="note"))
    add(Paragraph("Causes other than the field of view, such as too few stars or a poor image, "
                  "are collected in <b>chapter 6</b>.", st.body))

    add(PageBreak())

    # ======================================================= 5. how it works ===
    ext(h1("How it works", st, "5"))
    ext(steps([
        "<b>Read the image</b> - FITS or JPEG, color, or a single frame of a video can all be read. "
        "For a video, several frames are stacked to bring out faint stars. "
        "A star chart with black stars on white is recognized from the distribution of brightness and inverted automatically "
        "(if the background is the brightest and values extend greatly only toward the dark side, it is a chart).",
        "<b>Find the stars</b> - remove unevenness in the background, remove hot pixels "
        "and burned-in date and time text, and then detect only real stars. "
        "The threshold is lowered automatically until enough stars are found. "
        "When hot pixels and the like seem to have been detected as stars, as in long exposures with no dark-frame correction, "
        "the stars from an image passed through a 3x3 median filter are used first.",
        "<b>Match the star pattern</b> - from the detected star positions, "
        "the shapes of quadrilaterals made by 4 stars are matched against the index files, "
        "and the matching place is searched for over the whole sky (the same method as Astrometry.net; "
        "performed by an engine rewritten for zahyou based on the paper by Lang et al. 2010). "
        "This engine matches using only the star positions and does not convert the image into another form "
        "before handing it on, so mix-ups that flip the image upside down (a bug in v5) cannot happen.",
        "<b>Convert to coordinates and draw</b> - from the correspondences found, "
        "it calculates which point of the image is where in the sky, and draws the arrow toward the target.",
    ], st))
    add(Paragraph("When you are online and have an API key, the matching in step 3 is left to the "
                  "Astrometry.net server. Even then, only the detected star positions are sent first, "
                  "and if that does not solve it, the image file itself (the file you chose, not converted) "
                  "is sent (2.3). Otherwise, the engine inside zahyou does the same thing "
                  "using the index files in C:\\AstrometryData. "
                  "Up to v6, this matching was handed to astrometry.net inside WSL. "
                  "Because the method is the same, the answers are almost the same: "
                  "on the reference real images the image center differed from the v6 solution by about 0.9″.",
                  st.body))

    add(PageBreak())

    # =================================================== 6. troubleshooting ===
    ext(h1("When things do not work", st, "6"))
    ext(table([
        ["Symptom", "Likely cause and what to do"],
        ["You downloaded it but there is no zahyou.exe",
         "You did not answer the browser's warnings with Save / Keep. "
         "A half-finished file named \"Unconfirmed ....crdownload\" should be left behind. "
         "See <b>warnings 1 to 3 in 2.2</b>."],
        ["A gray \"Smart App Control\" dialog says it blocked the app",
         "This dialog cannot be passed on the spot. "
         "Turn the feature off (see <b>\"When the gray Smart App Control dialog appears\" in 2.2</b>, "
         "which also covers the risks)."],
        ["The blue \"Windows protected your PC\" screen",
         "Press <b>\"More info\" then \"Run anyway\"</b>. "
         "It appears because the exe is not signed; it is not a malfunction (<b>warning 5 in 2.2</b>)."],
        ["\"No image is selected.\"",
         "You have not chosen a file. Press \"Browse...\" on the [Analyze] tab, "
         "or drag the image into the window."],
        ["The analysis fails (too few stars)",
         "Expose longer, focus, and check for clouds. "
         "The log shows how many stars were detected; if it is below 10, "
         "review your shooting conditions."],
        ["The analysis fails (the field of view does not match)",
         "Look at the table in 4.2 and add the index files that fit your field of view. "
         "The message on failure gives the file names you need."],
        ["Offline: \"No usable index files\"",
         "There are no index-....fits files in the folder shown for the index files on the [Setup] tab "
         "(by default C:\\AstrometryData). Download them with \"Set up everything\" "
         "or point the folder to where they are."],
        ["\"The index file cannot be opened right now\"",
         "Another program has that index file open for writing "
         "(for example while it is being copied or unpacked). Wait until it finishes and solve again."],
        ["\"Not solved even with the median-filtered image\" appears",
         "Something smaller than a star, such as a hot pixel, seems to have been detected as a star "
         "(common in long exposures with no dark-frame correction). If you have a dark-corrected image, "
         "solve with that."],
        ["Offline analysis is very slow",
         "Entering the focal length (in the left column) fixes the search range and makes it much faster."],
        ["\"The API key is empty\" appears and \"Online only\" will not start",
         "The API key field is empty. Press \"Reset\" to restore the default key, or enter your own "
         "(\"When you are online\" in 2.3)."],
        ["The window does not open and a message box appears",
         "zahyou tries DirectX 12, then OpenGL, then software rendering, and shows the reason "
         "in a message box when none of them could open. Updating the graphics driver sometimes fixes it (chapter 3)."],
        ["Moving the figure is slow or the display looks wrong",
         "You can try another drawing method (--glow and --gpu in chapter 3). "
         "When you report it to the author, copy the second line of the \"Log\" on the [Analyze] tab "
         "(the one starting with \"Rendering:\" or similar) and attach it."],
        ["The arrow does not point at the target / the position is wrong",
         "The name or the coordinates of the target may be wrong. "
         "Check that the \"Image center\" coordinates shown on the screen match the place "
         "you thought you shot."],
    ], st, widths=[52 * mm, CONTENT_W - 52 * mm]))

    add(PageBreak())

    # ================================================ 7. update / uninstall ===
    ext(h1("Updating to a new version / uninstalling", st, "7"))

    ext(h2("Updating to a new version", st, "7.1"))
    add(Paragraph("<b>Just press \"Check for updates\" and then \"Update\" on the [Help] tab.</b> "
                  "zahyou asks GitHub whether there is a new version, and if so downloads it, "
                  "swaps it in and restarts.", st.body))
    ext(fig("app-help.png", 150,
            "Figure 18  The [Help] tab. The update buttons are at the upper right.", st))
    ext(steps([
        "Open the <b>[Help]</b> tab and press <b>\"Check for updates\"</b>.",
        "If there is a new version, its version and size are shown and "
        "<b>\"Update\"</b> becomes available.",
        "When you press it, everything proceeds automatically: download, verify the contents, "
        "swap in, and restart.",
    ], st))
    add(Paragraph("The downloaded file is <b>verified by SHA256</b> before it is swapped in. "
                  "If it does not match, it is discarded and nothing is swapped. "
                  "The previous version stays beside it as <b>zahyou.exe.old</b> only during the swap "
                  "and is <b>deleted the next time you start</b> "
                  "(up to v6 it was left as zahyou.exe.bak). "
                  "To go back to the previous version, download it from GitHub Releases and overwrite.", st.body))
    add(Paragraph("It also checks automatically when you start the app (and tells you only when there is a new version). "
                  "To stop the check, clear the checkbox in the same place.",
                  st.small))
    ext(callout("You can also swap it by hand", [
        "Download the new zahyou.exe from GitHub Releases (Appendix B) "
        "and overwrite the old one.",
        "If zahyou.exe is in a place you cannot write to (such as Program Files), "
        "the button cannot swap it in. In that case, move it to a place you can write to.",
    ], st, kind="note"))
    add(Paragraph("Your settings (target, focal length, colors, API key) and the remembered coordinates "
                  "and pixel scales all carry over. <b>The index files can stay as they are</b>. "
                  "If you had set Method to \"Offline (WSL) only\" in v6, "
                  "v13 reads it as \"Offline only\" "
                  "(it is written to the settings file in the same form as v6, "
                  "so the method does not change even if you go back to v6). "
                  "The astrometry.net you installed in WSL for v6 is no longer used (how to remove it is in 7.2).",
                  st.body))
    # Both the v6 and the v7 update features download the latest zahyou.exe from GitHub and swap it in.
    # The v6 exe is left as .bak, and v7 to v12 exes become .old and are deleted when v13 starts (zahyou-net cleanup_old_versions)
    ext(callout("Updating from v6 to v12", [
        "<b>\"Check for updates\" then \"Update\" on the [Help] tab of v6 to v12 all swap in v13</b> "
        "(even from v6 to v11, you go straight to v13). Your settings, remembered coordinates, index files "
        "and crossmatch table can be used as they are. "
        "The window starts in Japanese; switch it to English in the bottom bar (2.5).",
        "The v7 to v12 exes stay as zahyou.exe.old only during the swap and are deleted when you start v13. "
        "The v6 exe stays as zahyou.exe.bak (about 102 MB). "
        "v13 does not delete it, so you can delete it once v13 works.",
        "<b>To go back to a previous version</b>: for v7 to v12, download zahyou.exe of that version from GitHub Releases and overwrite; "
        "for v6, just rename zahyou.exe.bak back to zahyou.exe and put it in place. The settings can be used as they are. "
        "v6 does not use the value of the API key field, and saving settings in v6 erases it "
        "(the next time you open v13 it returns to the default key).",
        "<b>For the beta version (v7.0.0-beta.N)</b>, \"Check for updates\" offers v7 "
        "(it only looks for the same major version). "
        "After moving to v7, press \"Check for updates\" then \"Update\" again to get v13.",
    ], st, kind="note"))
    add(Paragraph("You can tell which version you are running from the <b>window title</b> "
                  "(\"zahyou v13 - ...\"; the v7 exe shows \"zahyou v7.0.0 - ...\").", st.body))

    ext(h2("Uninstalling (removing it)", st, "7.2"))
    add(Paragraph("zahyou is not installed, so <b>you only delete what you put there</b>. "
                  "The places it used are the following 4. They are listed from the ones "
                  "that are safest to delete downwards.", st.body))
    ext(table([
        ["What to delete", "Where", "Size", "Notes"],
        ["The program", "Where you put zahyou.exe", "14 MB", "Just delete it"],
        ["Settings and memory", "%LOCALAPPDATA%\\zahyou<br/>"
         "(see below)", "a few KB",
         "Settings and remembered coordinates"],
        ["Index files", "C:\\AstrometryData", "a few GB",
         "Only if you used offline analysis. The crossmatch table (about 2.1 GB) is in the same place"],
        ["The v6 analysis engine", "Inside WSL (Ubuntu)", "about 200 MB",
         "Only if you installed it for v6. Remove it with the steps below"],
    ], st, widths=[26 * mm, 52 * mm, 21 * mm, CONTENT_W - 99 * mm]))
    add(Paragraph("<b>%LOCALAPPDATA% is Windows' way of writing \"this person's settings "
                  "folder on this PC\"</b>. "
                  "In practice it points to the following place.", st.body))
    ext(code_block([
        "%LOCALAPPDATA%\\zahyou",
        "",
        "  | if your Windows user name is taro",
        "  v",
        "",
        "C:\\Users\\taro\\AppData\\Local\\zahyou",
    ], st))
    ext(callout("You cannot find it by browsing the folders", [
        "<b>AppData is a hidden folder</b>, so it does not show up even if you open C:\\Users\\(your name). "
        "Either of these opens it directly.",
        "1) Click the <b>address bar</b> of File Explorer (where the current location is shown), "
        "type <b>%LOCALAPPDATA%\\zahyou</b> and press Enter.",
        "2) Press <b>the Windows key and R</b> together, type the same thing in the box that appears, "
        "and press Enter.",
        "If you do not know your user name, open C:\\Users in File Explorer. "
        "The folder name listed there is it.",
        "The [Help] tab of the desktop app shows <b>the actual location on that PC</b>.",
    ], st, kind="note"))

    add(Paragraph("The analysis engine (astrometry.net) you installed in WSL for v6 is not used from v7 on. "
                  "It does no harm to leave it. To clean it up, type "
                  "<b>one of the two</b> below in the Ubuntu terminal.", st.body))
    add(Paragraph("(1) Remove astrometry.net (the settings file is removed too, "
                  "along with the backup file zahyou left)", st.small))
    ext(code_block([
        "sudo apt remove --purge astrometry.net",
        "sudo rm /etc/astrometry.cfg.bak-zahyou",
    ], st))
    add(Paragraph("(2) Keep astrometry.net for other uses, "
                  "and only restore the settings to how they were before zahyou changed them", st.small))
    ext(code_block([
        "sudo cp /etc/astrometry.cfg.bak-zahyou /etc/astrometry.cfg",
        "sudo rm /etc/astrometry.cfg.bak-zahyou",
    ], st))
    add(Paragraph(".bak-zahyou is the backup that v6 saved automatically before it rewrote "
                  "/etc/astrometry.cfg. The --purge in (1) also removes /etc/astrometry.cfg, "
                  "so there is no need to restore the backup afterwards.", st.small))

    ext(callout("Think carefully before removing WSL itself", [
        "WSL is not exclusive to zahyou. "
        "If you use it for other things, <b>do not remove it</b>.",
        "If you installed it only for zahyou, "
        "you can remove it in PowerShell as follows. "
        "<b>The first line erases everything inside Ubuntu (it cannot be undone).</b>",
    ], st))
    ext(code_block([
        "wsl --unregister Ubuntu",
        "wsl --uninstall",
    ], st))
    add(Paragraph("The second line removes WSL itself from Windows. "
                  "If you run only the first line, you can reinstall later with <font face='HackGen'>wsl --install</font>.",
                  st.small))

    add(PageBreak())

    # ========================================================== appendix ===
    ext(h1("Glossary", st, "Appendix A"))
    ext(table([
        ["Term", "Meaning"],
        ["Right ascension (RA)", "The east-west coordinate in the sky, like longitude on Earth."],
        ["Declination (Dec)", "The north-south coordinate in the sky, like latitude on Earth."],
        ["Arcminute (′)", "A unit of angle: 1/60 of a degree. The full Moon is about 31′ across."],
        ["Arcsecond (″)", "1/60 of an arcminute."],
        ["Field of view", "How wide a part of the sky one photo covers. The longer the focal length, the narrower it is."],
        ["Pixel scale", "How many arcseconds of sky one pixel covers."],
        ["WCS", "The correspondence table between the pixels of an image and sky coordinates. It is the answer of the analysis itself."],
        ["Plate solving", "Working out the position in the sky from a photo. This is the central function of this program."],
        ["Index file", "A file holding patterns of star arrangements (the index files). Used for matching."],
        ["WSL", "A mechanism for running Linux inside Windows. "
         "Up to v6 it was used for offline analysis (it is not needed from v7)."],
        ["API key", "A password used when querying nova.astrometry.net. "
         "The author's key is already in the field on the [Analyze] tab. "
         "If you register at nova.astrometry.net, you can see your own key on your own page."],
        ["FITS", "An image format commonly used in astronomy. It also stores information such as the shooting conditions."],
    ], st, widths=[36 * mm, CONTENT_W - 36 * mm]))

    ext(h1("References and sources", st, "Appendix B"))
    add(Paragraph("Distribution", st.h3))
    ext(bullets([
        "GitHub Releases (latest version): "
        "https://github.com/Akashi3060/zahyou/releases/latest<br/>"
        "Attached: zahyou.exe (desktop app), this manual (zahyou-manual-v4-en.pdf) and the Japanese manual, LICENSE.txt, "
        "THIRD-PARTY-NOTICES.md (a list of the libraries inside the exe), "
        "and SHA256SUMS.txt (the SHA256 of the files above). "
        "The v12 Release also holds the crossmatch table gaia-dr4-g16.zgaia (about 2.1 GB) "
        "(the button on the [Setup] tab downloads it from here).",
        "Source: https://github.com/Akashi3060/zahyou",
        "Distribution page (zahyou.exe, the manual, and zip files of the index files): "
        "https://cloud.akashi-kosaku.uk/s/M2sNsnA2K4oJ4Co",
    ], st))
    add(Paragraph("Original sources of the index files", st.h3))
    ext(bullets([
        "5200 series (LITE): "
        "https://portal.nersc.gov/project/cosmo/temp/dstn/index-5200/LITE/",
        "4100 series: https://data.astrometry.net/4100/",
    ], st))
    add(Paragraph("Software used", st.h3))
    ext(bullets([
        "Astrometry.net (Lang et al. 2010, AJ 139, 1782) - the source of the solving method, "
        "and the server for online analysis",
        "Desktop app: egui / eframe, wgpu, tiny-skia, image, ureq / rustls, "
        "rayon, memmap2 and others (213 Rust crates; the list is in THIRD-PARTY-NOTICES.md)",
        "SIMBAD and VizieR (CDS, Strasbourg; the Harvard mirror when VizieR cannot be reached) - "
        "used to look up coordinates from star names",
        "The list of IAU proper star names (WGSN) - used to look up catalog numbers from proper names (it is inside the exe)",
    ], st))

    add(Paragraph("License", st.h3))
    add(Paragraph("<b>zahyou itself is under the MIT License.</b> "
                  "You may use it freely, modify it and redistribute it. "
                  "Just keep the copyright notice.", st.body))
    ext(code_block([
        "Copyright (c) 2025-2026 Yoshitaka Fujikawa / AstroKIT,",
        "                        Kyushu Institute of Technology",
    ], st))
    ext(table([
        ["", "How it is handled"],
        ["zahyou's code", "MIT"],
        ["The 213 Rust crates inside zahyou.exe and the default fonts of the window",
         "MIT / Apache-2.0 / BSD / ISC / Zlib / SIL OFL and the like. "
         "<b>No GPL, LGPL or MPL is included</b>"],
        ["astrometry.net",
         "<b>Neither bundled nor called.</b> The solving method was rewritten "
         "from the paper and public documents, and no code is included"],
        ["Index files",
         "<b>Not bundled.</b> They are fetched from the original source at run time. "
         "Derived from Tycho-2 / Gaia DR2"],
        ["List of star proper names (675)",
         "Inside the exe. The names are from the IAU WGSN, and the designations, catalog numbers and coordinates are from CDS/SIMBAD (ODbL). "
         "<b>Not covered by the MIT License</b>"],
        ["Crossmatch table",
         "<b>Not bundled</b> (used only when you install it on the [Setup] tab). "
         "Made by the author from Gaia DR4, DR3 and others, under <b>CC BY-NC 3.0 IGO</b> (non-commercial, attribution required; "
         "credit ESA/Gaia/DPAC, and ESA for Hipparcos and Tycho; commercial use requires ESA's permission). "
         "The list of sources is in THIRD-PARTY-NOTICES.md"],
    ], st, widths=[62 * mm, CONTENT_W - 62 * mm]))
    add(Paragraph("The full texts are in <b>LICENSE.txt</b> and <b>THIRD-PARTY-NOTICES.md</b> on the "
                  "distribution page and in GitHub Releases. "
                  "The latter is generated mechanically from the dependencies that go into the exe (cargo metadata) "
                  "and each library's distribution, and the same text can also be read on the [Help] tab of the exe.",
                  st.small))

    add(HRule(CONTENT_W))
    add(Paragraph("The body text of this manual is set in Noto Sans JP (SIL Open Font License 1.1), "
                  "and the command parts in HackGen.", st.small))

    doc.multiBuild(f)
    return out_path


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
        HERE, "..", f"zahyou-manual-{VERSION}-en.pdf")
    p = build(os.path.abspath(out))
    print(f"wrote {p}  ({os.path.getsize(p)/1e6:.2f} MB)")
