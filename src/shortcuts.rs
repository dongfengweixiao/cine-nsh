//! Default mpv input bindings and categorized keyboard shortcut catalog.

pub const INTERNAL_BINDINGS: &str = r#"UP               no-osd add volume 5; show-text "Volume: ${volume}%" #Volume Increase
DOWN             no-osd add volume -5; show-text "Volume: ${volume}%" #Volume Decrease
WHEEL_UP         no-osd add volume 5; show-text "Volume: ${volume}%"
WHEEL_DOWN       no-osd add volume -5; show-text "Volume: ${volume}%"
k                nonrepeatable cycle pause; #Play/Pause
p                nonrepeatable cycle pause; #Play/Pause
SPACE            nonrepeatable cycle pause; #Play/Pause
c                nonrepeatable no-osd cycle sub-visibility; #Show/Hide Subtitles
z                nonrepeatable cycle sub; show-text "Subtitles: ${sub}" #Next Subtitle Track
Z                nonrepeatable cycle sub down; show-text "Subtitles: ${sub}" #Previous Subtitle Track
alt+z            nonrepeatable cycle secondary-sid; show-text "Secondary Subtitles: ${secondary-sid}"; #Next Secondary Subtitle Track
ctrl+z           nonrepeatable cycle secondary-sid down; show-text "Secondary Subtitles: ${secondary-sid}"; #Previous Secondary Subtitle Track
a                nonrepeatable cycle audio; show-text "Audio: ${audio}" #Next Audio Track
A                nonrepeatable cycle audio down; show-text "Audio: ${audio}" #Previous Audio Track
j                seek -10; show-text "<<" #Seek 10s Backward
l                seek 10; show-text ">>" #Seek 10s Forward
LEFT             seek -5; show-text "<<" #Seek 5s Backward
RIGHT            seek 5; show-text ">>" #Seek 5s Forward
F11              nonrepeatable cycle fullscreen; #Fullscreen
f                nonrepeatable cycle fullscreen; #Fullscreen
ESC              set fullscreen no; #Exit Fullscreen
=                add video-zoom 0.05; show-text "Zoom: ${video-zoom}" #Zoom In
+                add video-zoom 0.05; show-text "Zoom: ${video-zoom}" #Zoom In
-                add video-zoom -0.05; show-text "Zoom: ${video-zoom}" #Zoom Out
,                add sub-delay -0.1; show-text "Subtitle Delay: ${sub-delay}" #Decrease Subtitle Delay
.                add sub-delay +0.1; show-text "Subtitle Delay: ${sub-delay}" #Increase Subtitle Delay
PGUP             add sub-pos -1; show-text "Subtitle Position: ${sub-pos}" #Move Subtitles Up
PGDWN            add sub-pos +1; show-text "Subtitle Position: ${sub-pos}" #Move Subtitles Down
G                add sub-scale +0.05; show-text "Subtitle Scale: ${sub-scale}" #Increase Subtitle Scale
F                add sub-scale -0.05; show-text "Subtitle Scale: ${sub-scale}" #Decrease Subtitle Scale
m                nonrepeatable no-osd cycle mute; #Mute/Unmute
ctrl+-           add audio-delay -0.1; show-text "Audio Delay: ${audio-delay}" #Decrease Audio Delay
ctrl+=           add audio-delay 0.1; show-text "Audio Delay: ${audio-delay}" #Increase Audio Delay
ctrl+[           frame-step -1 seek; show-text "<<" #Go Back One Frame
ctrl+]           frame-step 1 seek; show-text ">>" #Advance One Frame
Ctrl+LEFT        nonrepeatable add chapter -1 #Seek to the Previous Chapter
Ctrl+RIGHT       nonrepeatable add chapter 1 #Seek to the Next Chapter
s                nonrepeatable screenshot #Take Screenshot With Subtitles
S                nonrepeatable screenshot video #Take Screenshot Without Subtitles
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

pub struct ShortcutSection {
    pub title: &'static str,
    pub items: &'static [(&'static str, &'static str)],
}

pub const SHORTCUT_SECTIONS: &[ShortcutSection] = &[
    ShortcutSection {
        title: "General",
        items: &[
            ("Open Files", "Ctrl+O"),
            ("Open Folder", "Ctrl+I"),
            ("Open URL", "Ctrl+U"),
            ("Add Files to Playlist", "Ctrl+Shift+O"),
            ("Add Folder to Playlist", "Ctrl+Shift+I"),
            ("Add URL to Playlist", "Ctrl+Shift+U"),
            ("Playlist", "Ctrl+P"),
            ("Watch History", "Ctrl+H"),
            ("Preferences", "Ctrl+,"),
            ("Keyboard Shortcuts", "Ctrl+?"),
            ("Quit", "Ctrl+Q"),
        ],
    },
    ShortcutSection {
        title: "Playback",
        items: &[
            ("Play/Pause", "Space / K / P"),
            ("Decrease / Increase Speed", "[ / ]"),
            ("Reset Playback Speed", "Backspace"),
            ("Set/Clear A-B Loop Points", "Ctrl+L"),
            ("Loop File", "Shift+L"),
            ("Previous / Next Playlist Item", "< / >"),
        ],
    },
    ShortcutSection {
        title: "Navigation",
        items: &[
            ("Seek ±5 Seconds", "Left / Right"),
            ("Seek ±10 Seconds", "J / L"),
            ("Previous / Next Chapter", "Ctrl+Left / Ctrl+Right"),
            ("Previous / Next Frame", "Ctrl+[ / Ctrl+]"),
        ],
    },
    ShortcutSection {
        title: "Audio & Volume",
        items: &[
            ("Volume Up / Down", "Up / Down / Wheel"),
            ("Mute/Unmute", "M"),
            ("Next / Previous Audio Track", "A / Shift+A"),
            ("Decrease / Increase Audio Delay", "Ctrl+- / Ctrl+="),
        ],
    },
    ShortcutSection {
        title: "Subtitles",
        items: &[
            ("Show/Hide Subtitles", "C"),
            ("Next / Previous Subtitle Track", "Z / Shift+Z"),
            ("Decrease / Increase Subtitle Delay", ", / ."),
            ("Decrease / Increase Subtitle Scale", "Shift+F / Shift+G"),
        ],
    },
    ShortcutSection {
        title: "Display & Video",
        items: &[
            ("Fullscreen", "F / F11 / Double-Click"),
            ("Exit Fullscreen", "Escape"),
            ("Zoom In / Out", "+ / -"),
            ("Contrast - / +", "1 / 2"),
            ("Brightness - / +", "3 / 4"),
            ("Gamma - / +", "5 / 6"),
            ("Saturation - / +", "7 / 8"),
            ("Take Screenshot With Subtitles", "S"),
            ("Take Screenshot Without Subtitles", "Shift+S"),
        ],
    },
];
