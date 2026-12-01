import { useCallback, useEffect, useRef, useState } from 'react'

const BGM_URL = '/cafe/audio/cafe-bgm.mp3'

function stop(audio: HTMLAudioElement): void {
  audio.pause()
  audio.currentTime = 0
}

/**
 * Owns the Cafe background music while the Cafe screen is mounted.
 *
 * The audio element is created with the screen, playback is attempted once on
 * open, and every path is paused and rewound when the screen goes away. A
 * refused autoplay leaves the control available without an unhandled rejection.
 */
export function useCafeBackgroundMusic() {
  const audioRef = useRef<HTMLAudioElement | null>(null)
  const [isPlaying, setIsPlaying] = useState(false)
  const [volume, setVolumeState] = useState(1)

  useEffect(() => {
    const audio = new Audio(BGM_URL)
    audio.loop = true
    audio.volume = 1
    audioRef.current = audio

    const handlePlay = () => setIsPlaying(true)
    const handlePause = () => setIsPlaying(false)
    audio.addEventListener('play', handlePlay)
    audio.addEventListener('pause', handlePause)

    void audio.play().catch(() => setIsPlaying(false))

    return () => {
      audio.removeEventListener('play', handlePlay)
      audio.removeEventListener('pause', handlePause)
      stop(audio)
      audioRef.current = null
    }
  }, [])

  const toggle = useCallback(() => {
    const audio = audioRef.current
    if (audio === null) {
      return
    }

    if (audio.paused) {
      void audio.play().catch(() => setIsPlaying(false))
    } else {
      stop(audio)
    }
  }, [])

  const setVolume = useCallback((nextVolume: number) => {
    const clamped = Math.min(1, Math.max(0, nextVolume))
    const audio = audioRef.current
    if (audio !== null) {
      audio.volume = clamped
    }
    setVolumeState(clamped)
  }, [])

  return { isPlaying, volume, toggle, setVolume }
}
