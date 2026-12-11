import { invoke } from "@tauri-apps/api/core"
import { toast } from "sonner"

function play({ id, url, volume = 100 }: { id: string, url: string, volume?: number }) {
    return invoke("play_sound", { key: id, soundUrl: url, volume: volume / 100 }).catch((e: string) => {
        console.error(e)
        toast.error(e)
    })
}

function stop(id?: string): void {
    if (id) {
        invoke("stop_sound", { key: id })
    } else {
        invoke("stop_all_sounds")
    }
}

function setCategoryVolume(category: string, volume: number) {
   invoke("set_category_volume", { category, volume })
}

export const player = Object.freeze({
    play,
    stop,
    setCategoryVolume
})