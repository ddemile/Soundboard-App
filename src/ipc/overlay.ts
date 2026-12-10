import { invoke } from "@tauri-apps/api/core";

function setSounds(sounds: {
    id: string;
    emoji: string;
    title: string;
}[]) {
    invoke("set_overlay_sounds", {
        sounds
    })
}

function restoreFocusedWindow() {
    return invoke("restore_focused_window")
}

export const overlay = Object.freeze({
    setSounds,
    restoreFocusedWindow
})