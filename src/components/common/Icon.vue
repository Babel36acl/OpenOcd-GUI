<script setup lang="ts">
const props = withDefaults(
  defineProps<{ name: string; size?: number | string; stroke?: number }>(),
  { size: 20, stroke: 1.7 },
)

const PATHS: Record<string, string[]> = {
  overview: ['M4 13h6V4H4v9Z', 'M14 20h6v-9h-6v9Z', 'M14 4v4', 'M4 17v3'],
  erase: ['M5 19h9', 'M4.6 12.4 11 6l6 6-6.4 6.4a2 2 0 0 1-2.8 0l-3.2-3.2a2 2 0 0 1 0-2.8Z', 'M9 9l6 6'],
  memory: ['M7 4h10v16H7z', 'M10 8h4v3h-4z', 'M4 8h3M4 16h3M17 8h3M17 16h3'],
  settings: ['M12 15.2a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4Z', 'M19.4 13.5a7.6 7.6 0 0 0 0-3l1.8-1.4-2-3.4-2.1.8a7.6 7.6 0 0 0-2.6-1.5L14.2 2h-4l-.3 2.3a7.6 7.6 0 0 0-2.6 1.5l-2.1-.8-2 3.4L5 9.8a7.6 7.6 0 0 0 0 3l-1.8 1.4 2 3.4 2.1-.8a7.6 7.6 0 0 0 2.6 1.5l.3 2.3h4l.3-2.3a7.6 7.6 0 0 0 2.6-1.5l2.1.8 2-3.4-1.8-1.4Z'],
  terminal: ['M4 5h16v14H4z', 'm7 9 3 3-3 3', 'M12.5 15H17'],
  download: ['M12 4v11', 'm7.5 10.5 4.5 4.5 4.5-4.5', 'M4 19h16'],
  upload: ['M12 20V9', 'm7.5 13.5 4.5-4.5 4.5 4.5', 'M4 5h16'],
  refresh: ['M20 12a8 8 0 1 1-2.4-5.7', 'M20 4v4h-4'],
  play: ['m8 5 11 7-11 7V5Z'],
  pause: ['M8 5v14M16 5v14'],
  undo: ['M4 12a8 8 0 1 0 2.4-5.7', 'M4 4v4h4'],
  power: ['M12 4v8', 'M7.5 7a7 7 0 1 0 9 0'],
  usb: ['M12 21V7', 'M12 7V3', 'M9 5h6', 'M12 12l4-2.5V7', 'M12 16l-4-2.5V11'],
  chip: ['M8 8h8v8H8z', 'M6 4h12v16H6z', 'M10 2v2M14 2v2M10 20v2M14 20v2M2 10h2M2 14h2M20 10h2M20 14h2'],
  shield: ['M12 3 5 6v5c0 4.4 3 8 7 10 4-2 7-5.6 7-10V6l-7-3Z'],
  unlock: ['M6 11h12v9H6z', 'M9 11V8a3 3 0 0 1 5.8-1'],
  lock: ['M6 11h12v9H6z', 'M9 11V8a3 3 0 0 1 6 0v3'],
  warn: ['M12 4 3 20h18L12 4Z', 'M12 10v4', 'M12 17h.01'],
  copy: ['M9 9h11v11H9z', 'M5 15V4h11'],
  check: ['m5 12.5 4.5 4.5L19 7'],
  close: ['M6 6l12 12M18 6 6 18'],
  chevron: ['m9 6 6 6-6 6'],
  down: ['m6 9 6 6 6-6'],
  search: ['M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14Z', 'm16 16 4 4'],
  folder: ['M3 7h6l2 2h10v10H3V7Z'],
  save: ['M5 4h11l3 3v13H5V4Z', 'M8 4v6h8V4', 'M8 20v-6h8v6'],
  plus: ['M12 5v14M5 12h14'],
  trash: ['M4 7h16', 'M9 7V4h6v3', 'M6 7l1 13h10l1-13'],
  sun: ['M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10Z', 'M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4'],
  moon: ['M20 14.5A8 8 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5Z'],
  menu: ['M4 7h16M4 12h16M4 17h16'],
  info: ['M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z', 'M12 11v6', 'M12 8h.01'],
  clock: ['M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z', 'M12 7v5l3 2'],
  file: ['M6 3h8l4 4v14H6V3Z', 'M14 3v4h4'],
  bolt: ['m13 3-9 11h7l-1 7 9-11h-7l1-7Z'],
  target: ['M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Z', 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8Z', 'M12 12h.01'],
  grid: ['M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z'],
  pin: ['M9 3h6l-1 5 4 4v2h-5v6l-1 1-1-1v-6H6v-2l4-4-1-5Z'],
  expand: ['M4 9V4h5', 'M20 15v5h-5', 'M4 4l6 6', 'M20 20l-6-6'],
  collapse: ['M9 4v5H4', 'M15 20v-5h5', 'M4 9l6-6', 'M20 15l-6 6'],
}
</script>

<template>
  <svg
    :width="props.size"
    :height="typeof props.size === 'number' ? props.size : props.size"
    viewBox="0 0 24 24"
    fill="none"
    aria-hidden="true"
    class="icon"
  >
    <path
      v-for="(d, i) in PATHS[props.name] ?? PATHS.info"
      :key="i"
      :d="d"
      stroke="currentColor"
      :stroke-width="props.stroke"
      stroke-linecap="round"
      stroke-linejoin="round"
    />
  </svg>
</template>

<style scoped>
.icon {
  display: block;
  flex: none;
}
</style>
