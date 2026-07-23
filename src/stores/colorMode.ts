import { defineStore } from 'pinia';
import { ref, watch } from 'vue';

type ColorMode = 'light' | 'dark';

export const useColorModeStore = defineStore('colorMode', () => {
  const mode = ref<ColorMode>('light');

  function init() {
    const stored = localStorage.getItem('colorMode') as ColorMode | null;
    if (stored) {
      mode.value = stored;
    } else if (window.matchMedia('(prefers-color-scheme: dark)').matches) {
      mode.value = 'dark';
    }
    updateDocumentClass();
  }

  function toggle() {
    mode.value = mode.value === 'light' ? 'dark' : 'light';
    updateDocumentClass();
  }

  function setMode(newMode: ColorMode) {
    mode.value = newMode;
    updateDocumentClass();
  }

  function updateDocumentClass() {
    if (mode.value === 'dark') {
      document.documentElement.classList.add('dark');
    } else {
      document.documentElement.classList.remove('dark');
    }
  }

  watch(mode, (newMode) => {
    localStorage.setItem('colorMode', newMode);
  });

  return {
    mode,
    init,
    toggle,
    setMode,
  };
});
