//! Default mpv input bindings and categorized keyboard shortcut catalog
//! aligned with original Cine's `shortcuts-dialog.blp` and `shortcuts.py`.

pub const INTERNAL_BINDINGS: &str = r#"UP               no-osd add volume 5; show-text "Volume: ${volume}%" #Volume Increase
DOWN             no-osd add volume -5; show-text "Volume: ${volume}%" #Volume Decrease
WHEEL_UP         no-osd add volume 5; show-text "Volume: ${volume}%"
WHEEL_DOWN       no-osd add volume -5; show-text "Volume: ${volume}%"
k                nonrepeatable cycle pause; #Play/Pause
p                nonrepeatable cycle pause; #Play/Pause
SPACE            nonrepeatable cycle pause; #Play/Pause
c                nonrepeatable no-osd cycle sub-visibility; no-osd set user-data/show-icon "yes" #Show/Hide Subtitles
z                nonrepeatable cycle sub; show-text "Subtitles: ${sub}" #Next Subtitle Track
Z                nonrepeatable cycle sub down; show-text "Subtitles: ${sub}" #Previous Subtitle Track
alt+z            nonrepeatable cycle secondary-sid; show-text "Secondary Subtitles: ${secondary-sid}"; #Next Secondary Subtitle Track
ctrl+z           nonrepeatable cycle secondary-sid down; show-text "Secondary Subtitles: ${secondary-sid}"; #Previous Secondary Subtitle Track
a                nonrepeatable cycle audio; show-text "Audio: ${audio}" #Next Audio Track
A                nonrepeatable cycle audio down; show-text "Audio: ${audio}" #Previous Audio Track
j                seek -10; show-text "🞀🞀" #Seek 10s Backward
l                seek 10; show-text "🞂🞂" #Seek 10s Forward
LEFT             seek -5; show-text "🞀🞀" #Seek 5s Backward
RIGHT            seek 5; show-text "🞂🞂" #Seek 5s Forward
F11              nonrepeatable cycle fullscreen; #Fullscreen
f                nonrepeatable cycle fullscreen; #Fullscreen
ESC              set fullscreen no; #Exit Fullscreen
MBTN_LEFT_DBL    nonrepeatable cycle fullscreen
MBTN_MID         nonrepeatable cycle fullscreen
MBTN_BACK        playlist-prev;
MBTN_FORWARD     playlist-next;
WHEEL_LEFT       seek -5 keyframes; show-text "🞀🞀"
WHEEL_RIGHT      seek 5 keyframes; show-text "🞂🞂"
shift+WHEEL_DOWN seek -5 keyframes; show-text "🞀🞀"
shift+WHEEL_UP   seek 5 keyframes; show-text "🞂🞂"
=                add video-zoom 0.05; show-text "Zoom: ${video-zoom}" #Zoom In
+                add video-zoom 0.05; show-text "Zoom: ${video-zoom}" #Zoom In
-                add video-zoom -0.05; show-text "Zoom: ${video-zoom}" #Zoom Out
Ctrl+WHEEL_UP    script-binding positioning/cursor-centric-zoom 0.05
Ctrl+WHEEL_DOWN  script-binding positioning/cursor-centric-zoom -0.05
,                add sub-delay -0.1; show-text "Subtitle Delay: ${sub-delay}" #Decrease Subtitle Delay
.                add sub-delay +0.1; show-text "Subtitle Delay: ${sub-delay}" #Increase Subtitle Delay
PGUP             add sub-pos -1; show-text "Subtitle Position: ${sub-pos}" #Move Subtitles Up
PGDWN            add sub-pos +1; show-text "Subtitle Position: ${sub-pos}" #Move Subtitles Down
G                add sub-scale +0.05; show-text "Subtitle Scale: ${sub-scale}" #Increase Subtitle Scale
F                add sub-scale -0.05; show-text "Subtitle Scale: ${sub-scale}" #Decrease Subtitle Scale
m                nonrepeatable no-osd cycle mute; no-osd set user-data/show-icon "yes" #Mute/Unmute
ctrl+-           add audio-delay -0.1; show-text "Audio Delay: ${audio-delay}" #Decrease Audio Delay
ctrl+=           add audio-delay 0.1; show-text "Audio Delay: ${audio-delay}" #Increase Audio Delay
ctrl++           add audio-delay 0.1; show-text "Audio Delay: ${audio-delay}" #Increase Audio Delay
ctrl+[           frame-step -1 seek; show-text "🞀🞀" #Go Back One Frame
ctrl+]           frame-step 1 seek; show-text "🞂🞂" #Advance One Frame
Ctrl+LEFT        nonrepeatable add chapter -1 #Seek to the Previous Chapter
Ctrl+RIGHT       nonrepeatable add chapter 1 #Seek to the Next Chapter
s                nonrepeatable screenshot #Take Screenshot With Subtitles
S                nonrepeatable screenshot video #Take Screenshot Without Subtitles
i                nonrepeatable script-binding stats/display-stats #Statistics
I                nonrepeatable script-binding stats/display-stats-toggle #Statistics Overlay
ctrl+l           nonrepeatable ab-loop #Set/Clear A-B Loop Points
L                nonrepeatable cycle-values loop-file "inf" "no"; show-text "Loop: ${loop-file}" #Loop File
1                add contrast -1; show-text "Contrast: ${contrast}" #Decrease Contrast
2                add contrast 1; show-text "Contrast: ${contrast}" #Increase Contrast
3                add brightness -1; show-text "Brightness: ${brightness}" #Decrease Brightness
4                add brightness 1; show-text "Brightness: ${brightness}" #Increase Brightness
5                add gamma -1; show-text "Gamma: ${gamma}" #Decrease Gamma
6                add gamma 1; show-text "Gamma: ${gamma}" #Increase Gamma
7                add saturation -1; show-text "Saturation: ${saturation}" #Decrease Saturation
8                add saturation 1; show-text "Saturation: ${saturation}" #Increase Saturation
[                nonrepeatable multiply speed 1/1.1; show-text "Speed: ${speed}x" #Decrease Playback Speed
]                nonrepeatable multiply speed 1.1; show-text "Speed: ${speed}x" #Increase Playback Speed
BS               set speed 1.0; show-text "Speed: ${speed}x" #Reset Playback Speed
"#;

pub struct ShortcutItem {
    pub title: &'static str,
    /// Alternative key chords (e.g. `&[&["Ctrl", "W"], &["Q"]]`).
    pub chords: &'static [&'static [&'static str]],
}

pub struct ShortcutSection {
    pub title: &'static str,
    pub items: &'static [ShortcutItem],
}

pub const SHORTCUT_SECTIONS: &[ShortcutSection] = &[
    ShortcutSection {
        title: "General",
        items: &[
            ShortcutItem { title: "New Window", chords: &[&["Ctrl", "N"]] },
            ShortcutItem { title: "Open Files", chords: &[&["Ctrl", "O"]] },
            ShortcutItem { title: "Open Folder", chords: &[&["Ctrl", "I"]] },
            ShortcutItem { title: "Open URL", chords: &[&["Ctrl", "U"]] },
            ShortcutItem { title: "Add Files to Playlist", chords: &[&["Ctrl", "Shift", "O"]] },
            ShortcutItem { title: "Add Folder to Playlist", chords: &[&["Ctrl", "Shift", "I"]] },
            ShortcutItem { title: "Add URL to Playlist", chords: &[&["Ctrl", "Shift", "U"]] },
            ShortcutItem { title: "Playlist", chords: &[&["Ctrl", "P"]] },
            ShortcutItem { title: "Open Subtitles Menu", chords: &[&["Ctrl", "S"]] },
            ShortcutItem { title: "Open Audio Menu", chords: &[&["Ctrl", "A"]] },
            ShortcutItem { title: "Open Chapters Menu", chords: &[&["Ctrl", "C"]] },
            ShortcutItem { title: "Watch History", chords: &[&["Ctrl", "H"]] },
            ShortcutItem { title: "Preferences", chords: &[&["Ctrl", ","]] },
            ShortcutItem { title: "Show Shortcuts", chords: &[&["Ctrl", "?"]] },
            ShortcutItem { title: "Close Window", chords: &[&["Q"], &["Ctrl", "W"]] },
            ShortcutItem { title: "Save Session", chords: &[&["Ctrl", "Shift", "S"]] },
            ShortcutItem { title: "Save Session and Close", chords: &[&["Shift", "Q"]] },
            ShortcutItem { title: "Quit", chords: &[&["Ctrl", "Q"]] },
        ],
    },
    ShortcutSection {
        title: "Subtitles",
        items: &[
            ShortcutItem { title: "Show/Hide Subtitles", chords: &[&["C"]] },
            ShortcutItem { title: "Next Subtitle Track", chords: &[&["Z"]] },
            ShortcutItem { title: "Previous Subtitle Track", chords: &[&["Shift", "Z"]] },
            ShortcutItem { title: "Next Secondary Subtitle Track", chords: &[&["Alt", "Z"]] },
            ShortcutItem { title: "Previous Secondary Subtitle Track", chords: &[&["Ctrl", "Z"]] },
            ShortcutItem { title: "Decrease Subtitle Delay", chords: &[&[","]] },
            ShortcutItem { title: "Increase Subtitle Delay", chords: &[&["."]] },
            ShortcutItem { title: "Move Subtitles Up", chords: &[&["PgUp"]] },
            ShortcutItem { title: "Move Subtitles Down", chords: &[&["PgDn"]] },
            ShortcutItem { title: "Increase Subtitle Scale", chords: &[&["Shift", "G"]] },
            ShortcutItem { title: "Decrease Subtitle Scale", chords: &[&["Shift", "F"]] },
        ],
    },
    ShortcutSection {
        title: "Audio & Volume",
        items: &[
            ShortcutItem { title: "Volume Increase", chords: &[&["↑"]] },
            ShortcutItem { title: "Volume Decrease", chords: &[&["↓"]] },
            ShortcutItem { title: "Mute/Unmute", chords: &[&["M"]] },
            ShortcutItem { title: "Next Audio Track", chords: &[&["A"]] },
            ShortcutItem { title: "Previous Audio Track", chords: &[&["Shift", "A"]] },
            ShortcutItem { title: "Decrease Audio Delay", chords: &[&["Ctrl", "-"]] },
            ShortcutItem { title: "Increase Audio Delay", chords: &[&["Ctrl", "="]] },
        ],
    },
    ShortcutSection {
        title: "Navigation",
        items: &[
            ShortcutItem { title: "Seek 5s Backward", chords: &[&["←"]] },
            ShortcutItem { title: "Seek 5s Forward", chords: &[&["→"]] },
            ShortcutItem { title: "Seek 10s Backward", chords: &[&["J"]] },
            ShortcutItem { title: "Seek 10s Forward", chords: &[&["L"]] },
            ShortcutItem { title: "Go Back One Frame", chords: &[&["Ctrl", "["]] },
            ShortcutItem { title: "Advance One Frame", chords: &[&["Ctrl", "]"]] },
            ShortcutItem { title: "Seek to the Previous Chapter", chords: &[&["Ctrl", "←"]] },
            ShortcutItem { title: "Seek to the Next Chapter", chords: &[&["Ctrl", "→"]] },
        ],
    },
    ShortcutSection {
        title: "Display & Video",
        items: &[
            ShortcutItem { title: "Fullscreen", chords: &[&["F"], &["F11"]] },
            ShortcutItem { title: "Exit Fullscreen", chords: &[&["Esc"]] },
            ShortcutItem { title: "Zoom In", chords: &[&["="], &["+"]] },
            ShortcutItem { title: "Zoom Out", chords: &[&["-"]] },
            ShortcutItem { title: "Decrease Contrast", chords: &[&["1"]] },
            ShortcutItem { title: "Increase Contrast", chords: &[&["2"]] },
            ShortcutItem { title: "Decrease Brightness", chords: &[&["3"]] },
            ShortcutItem { title: "Increase Brightness", chords: &[&["4"]] },
            ShortcutItem { title: "Decrease Gamma", chords: &[&["5"]] },
            ShortcutItem { title: "Increase Gamma", chords: &[&["6"]] },
            ShortcutItem { title: "Decrease Saturation", chords: &[&["7"]] },
            ShortcutItem { title: "Increase Saturation", chords: &[&["8"]] },
        ],
    },
    ShortcutSection {
        title: "Playback",
        items: &[
            ShortcutItem { title: "Play/Pause", chords: &[&["Space"], &["K"], &["P"]] },
            ShortcutItem { title: "Set/Clear A-B Loop Points", chords: &[&["Ctrl", "L"]] },
            ShortcutItem { title: "Loop File", chords: &[&["Shift", "L"]] },
            ShortcutItem { title: "Decrease Playback Speed", chords: &[&["["]] },
            ShortcutItem { title: "Increase Playback Speed", chords: &[&["]"]] },
            ShortcutItem { title: "Reset Playback Speed", chords: &[&["Backspace"]] },
        ],
    },
    ShortcutSection {
        title: "Miscellaneous",
        items: &[
            ShortcutItem { title: "Take Screenshot With Subtitles", chords: &[&["S"]] },
            ShortcutItem { title: "Take Screenshot Without Subtitles", chords: &[&["Shift", "S"]] },
            ShortcutItem { title: "Statistics", chords: &[&["I"]] },
            ShortcutItem { title: "Statistics Overlay", chords: &[&["Shift", "I"]] },
        ],
    },
];
