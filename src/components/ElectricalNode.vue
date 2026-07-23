<script setup lang="ts">
import { computed } from 'vue';
import { Cpu, Zap, CircleDot, Server, Lightbulb, Link } from 'lucide-vue-next';
import type { NodeType } from '../types';

const props = defineProps<{
  data: {
    label: string;
    pe: number;
    ic: number;
    nodeType: NodeType;
    isFireLoad?: boolean;
    isSelected?: boolean;
  };
}>();

const nodeIcon = computed(() => {
  switch (props.data.nodeType) {
    case 'TRANSFORMER':
      return Zap;
    case 'BUS_BAR':
      return CircleDot;
    case 'PDB_SINGLE':
      return Server;
    case 'PDB_DOUBLE':
      return Cpu;
    case 'LOAD':
      return Lightbulb;
    default:
      return Cpu;
  }
});

const nodeColor = computed(() => {
  switch (props.data.nodeType) {
    case 'TRANSFORMER':
      return { bg: 'bg-indigo-50 dark:bg-indigo-900/40', border: 'border-indigo-200 dark:border-indigo-700', icon: 'text-indigo-500', badge: 'bg-indigo-100 dark:bg-indigo-800/50 text-indigo-600 dark:text-indigo-400' };
    case 'BUS_BAR':
      return { bg: 'bg-green-50 dark:bg-green-900/40', border: 'border-green-200 dark:border-green-700', icon: 'text-green-500', badge: 'bg-green-100 dark:bg-green-800/50 text-green-600 dark:text-green-400' };
    case 'PDB_SINGLE':
      return { bg: 'bg-blue-50 dark:bg-blue-900/40', border: 'border-blue-200 dark:border-blue-700', icon: 'text-blue-500', badge: 'bg-blue-100 dark:bg-blue-800/50 text-blue-600 dark:text-blue-400' };
    case 'PDB_DOUBLE':
      return { bg: 'bg-amber-50 dark:bg-amber-900/40', border: 'border-amber-200 dark:border-amber-700', icon: 'text-amber-500', badge: 'bg-amber-100 dark:bg-amber-800/50 text-amber-600 dark:text-amber-400' };
    case 'LOAD':
      return { bg: 'bg-purple-50 dark:bg-purple-900/40', border: 'border-purple-200 dark:border-purple-700', icon: 'text-purple-500', badge: 'bg-purple-100 dark:bg-purple-800/50 text-purple-600 dark:text-purple-400' };
    default:
      return { bg: 'bg-gray-50 dark:bg-gray-800', border: 'border-gray-200 dark:border-gray-700', icon: 'text-gray-500', badge: 'bg-gray-100 dark:bg-gray-700 text-gray-600 dark:text-gray-400' };
  }
});

const selectedStyle = computed(() => {
  const baseColors = nodeColor.value;
  const colorMap: Record<string, { border: string; shadow: string; glow: string }> = {
    'TRANSFORMER': { border: 'border-indigo-500 ring-2 ring-indigo-500/40', shadow: 'shadow-xl shadow-indigo-500/40 dark:shadow-indigo-900/60', glow: 'bg-indigo-500/20' },
    'BUS_BAR': { border: 'border-green-500 ring-2 ring-green-500/40', shadow: 'shadow-xl shadow-green-500/40 dark:shadow-green-900/60', glow: 'bg-green-500/20' },
    'PDB_SINGLE': { border: 'border-blue-500 ring-2 ring-blue-500/40', shadow: 'shadow-xl shadow-blue-500/40 dark:shadow-blue-900/60', glow: 'bg-blue-500/20' },
    'PDB_DOUBLE': { border: 'border-amber-500 ring-2 ring-amber-500/40', shadow: 'shadow-xl shadow-amber-500/40 dark:shadow-amber-900/60', glow: 'bg-amber-500/20' },
    'LOAD': { border: 'border-purple-500 ring-2 ring-purple-500/40', shadow: 'shadow-xl shadow-purple-500/40 dark:shadow-purple-900/60', glow: 'bg-purple-500/20' },
  };

  if (props.data.isSelected) {
    const colors = colorMap[props.data.nodeType] || colorMap['PDB_SINGLE'];
    return {
      border: colors.border,
      shadow: colors.shadow,
      bg: baseColors.bg,
      scale: 'scale-105',
      glow: colors.glow,
    };
  }
  return {
    border: baseColors.border,
    shadow: 'shadow-md dark:shadow-slate-800',
    bg: baseColors.bg,
    scale: 'scale-100',
    glow: '',
  };
});
</script>

<template>
  <div
    class="group relative rounded-xl border-2 p-3 min-w-[140px] cursor-pointer transition-all duration-200 ease-out"
    :class="[selectedStyle.bg, selectedStyle.border, selectedStyle.shadow, selectedStyle.scale]"
  >
    <div v-if="data.isSelected && selectedStyle.glow" class="absolute -inset-0.5 rounded-xl blur-md -z-10 animate-pulse" :class="selectedStyle.glow"></div>

    <div v-if="data.isFireLoad" class="absolute -top-2 -right-2">
      <div class="flex items-center gap-1 bg-red-500 text-white text-[10px] px-2 py-0.5 rounded-full">
        <Link class="w-3 h-3" />
        <span>消防</span>
      </div>
    </div>

    <div class="flex items-center gap-2 mb-2">
      <div class="w-7 h-7 rounded-lg flex items-center justify-center" :class="nodeColor.bg">
        <component :is="nodeIcon" class="w-4 h-4" :class="nodeColor.icon" />
      </div>
      <div class="flex-1 min-w-0">
        <span class="text-xs font-semibold text-gray-800 dark:text-gray-100 truncate block">{{ data.label }}</span>
      </div>
    </div>

    <div class="flex items-center gap-2">
      <span class="inline-flex items-center gap-1 text-[10px] font-medium px-2 py-0.5 rounded-full" :class="nodeColor.badge">
        <span>Pe</span>
        <span>{{ data.pe }}</span>
        <span class="text-[9px]">kW</span>
      </span>
      <span class="inline-flex items-center gap-1 text-[10px] font-medium px-2 py-0.5 rounded-full bg-slate-100 dark:bg-slate-700 text-slate-600 dark:text-slate-300">
        <span>Ic</span>
        <span>{{ data.ic.toFixed(1) }}</span>
        <span class="text-[9px]">A</span>
      </span>
    </div>
  </div>
</template>
