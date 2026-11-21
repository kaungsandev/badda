import type { BuildStep, Menu, MenuOption } from '../model/types'

/** Human names of the eight build steps. */
export const STEP_LABELS: Record<BuildStep, string> = {
  size: 'Size',
  base: 'Base',
  temperature: 'Temperature',
  milk: 'Milk',
  flavour: 'Flavour',
  extra: 'Extra',
  sugar: 'Sugar',
  serve: 'Serve',
}

/** The catalogue entries valid for `step`; `serve` has none. */
export function optionsForStep(menu: Menu, step: BuildStep): readonly MenuOption[] {
  switch (step) {
    case 'size':
      return menu.sizes
    case 'base':
      return menu.bases
    case 'temperature':
      return menu.temperatures
    case 'milk':
      return menu.milks
    case 'flavour':
      return menu.flavours
    case 'extra':
      return menu.extras
    case 'sugar':
      return menu.sugars
    case 'serve':
      return []
  }
}

/** A catalogue name; the "none" flavour and extra carry an empty name. */
export function optionName(option: MenuOption): string {
  return option.name.trim() === '' ? 'None' : option.name
}

/** Resolves a placed option id back to its name, falling back to the id. */
export function chosenOptionName(menu: Menu, step: BuildStep, optionId: string): string {
  const option = optionsForStep(menu, step).find((candidate) => candidate.id === optionId)

  return option ? optionName(option) : optionId
}
