import { useState } from 'react'
import { Music2, Play, Square } from 'lucide-react'

import { Button } from '@/components/ui/Button'

type CafeBackgroundMusicProps = {
  readonly isPlaying: boolean
  readonly volume: number
  readonly onToggle: () => void
  readonly onVolumeChange: (volume: number) => void
}

/**
 * Cafe header control for the Cafe background music. Pure presentation: the
 * playing state, volume and actions come from the owning hook. Only the music
 * icon is shown until it is hovered, focused or clicked.
 */
export function CafeBackgroundMusic({
  isPlaying,
  volume,
  onToggle,
  onVolumeChange,
}: CafeBackgroundMusicProps) {
  const [isExpanded, setIsExpanded] = useState(false)

  return (
    <div className="group flex items-center">
      <button
        type="button"
        className="grid size-8 shrink-0 place-items-center rounded-full border border-border bg-background text-muted-foreground outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
        aria-label="Cafe music controls"
        aria-expanded={isExpanded}
        aria-controls="cafe-bgm-controls"
        onClick={() => setIsExpanded((expanded) => !expanded)}
      >
        <Music2 aria-hidden="true" className={`size-4 ${isPlaying ? 'animate-pulse' : ''}`} />
      </button>

      <div
        id="cafe-bgm-controls"
        className={`${isExpanded ? 'flex' : 'hidden'} items-center gap-2 rounded-full border border-border bg-background py-1 pl-3 pr-1 group-hover:flex group-focus-within:flex`}
      >
        <span className="text-[0.68rem] font-medium text-muted-foreground">
          {isPlaying ? 'Now playing' : 'Music stopped'}
        </span>
        <input
          type="range"
          min={0}
          max={1}
          step={0.05}
          value={volume}
          aria-label="Cafe music volume"
          className="h-1.5 w-20 cursor-pointer accent-primary"
          onChange={(event) => onVolumeChange(Number(event.target.value))}
        />
        <Button
          type="button"
          size="icon"
          variant="ghost"
          className="size-7"
          aria-label={isPlaying ? 'Stop cafe music' : 'Play cafe music'}
          onClick={onToggle}
        >
          {isPlaying ? (
            <Square aria-hidden="true" className="size-3.5" />
          ) : (
            <Play aria-hidden="true" className="size-3.5" />
          )}
        </Button>
      </div>
    </div>
  )
}
