<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { ChevronRight, ChevronDown, Zap, CircleDot, Server, Cpu, Lightbulb, Link, Check, Plus, Trash2, Pencil, Copy, Trash } from 'lucide-vue-next';
import { useTopologyStore } from '../stores/topology';
import type { NodeType } from '../types';

const props = defineProps<{
  node: {
    title: string;
    key: string;
    isShadow: boolean;
    nodeType?: NodeType;
    children?: any[];
  };
  expandedKeys: Set<string>;
}>();

const emit = defineEmits<{
  (e: 'toggle-expand', key: string): void;
  (e: 'select', key: string): void;
  (e: 'add-node', key: string): void;
  (e: 'delete-node', key: string): void;
}>();

const store = useTopologyStore();
const isEditing = ref(false);
const editValue = ref('');
const editInputRef = ref<HTMLInputElement | null>(null);

const contextMenu = ref({
  visible: false,
  x: 0,
  y: 0,
});

function getNodeIcon(nodeType?: NodeType) {
  switch (nodeType) {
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
      return Server;
  }
}

function isSelected() {
  return store.selectedNodeId === props.node.key.replace('-shadow', '');
}

function isExpanded() {
  return props.expandedKeys.has(props.node.key);
}

function startEdit() {
  if (props.node.isShadow) return;
  isEditing.value = true;
  editValue.value = props.node.title;
  setTimeout(() => {
    editInputRef.value?.focus();
    editInputRef.value?.select();
  }, 50);
}

function commitEdit() {
  if (editValue.value.trim()) {
    const actualId = props.node.key.replace('-shadow', '');
    store.renameNode(actualId, editValue.value.trim());
  }
  isEditing.value = false;
}

function cancelEdit() {
  isEditing.value = false;
}

function handleContextMenu(e: MouseEvent) {
  if (props.node.isShadow || props.node.nodeType !== 'TRANSFORMER') return;
  
  e.preventDefault();
  e.stopPropagation();
  
  contextMenu.value = {
    visible: true,
    x: e.clientX,
    y: e.clientY,
  };
}

function closeContextMenu() {
  contextMenu.value.visible = false;
}

function handleRename() {
  closeContextMenu();
  startEdit();
}

function handleCopySubtree() {
  const actualId = props.node.key.replace('-shadow', '');
  store.copySubtree(actualId);
  closeContextMenu();
}

function handleDeleteSubtree() {
  const actualId = props.node.key.replace('-shadow', '');
  store.deleteSubtree(actualId);
  closeContextMenu();
}

function handleKeyDown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    closeContextMenu();
  }
}

function handleGlobalClick(e: MouseEvent) {
  const target = e.target as HTMLElement;
  if (!target.closest('.context-menu-container')) {
    closeContextMenu();
  }
}

onMounted(() => {
  document.addEventListener('keydown', handleKeyDown);
  document.addEventListener('click', handleGlobalClick);
});

onUnmounted(() => {
  document.removeEventListener('keydown', handleKeyDown);
  document.removeEventListener('click', handleGlobalClick);
});
</script>

<template>
  <div>
    <div
      class="group flex items-center gap-2 px-2 py-1.5 rounded-lg cursor-pointer transition-all duration-150"
      :class="[
        isSelected() ? 'bg-blue-50 dark:bg-blue-900/30 text-blue-700 dark:text-blue-400' : 'hover:bg-slate-100 dark:hover:bg-slate-700 text-slate-700 dark:text-slate-200'
      ]"
      @click="emit('select', node.key)"
      @dblclick="startEdit"
      @contextmenu="handleContextMenu"
    >
      <button
        v-if="node.children && node.children.length > 0"
        class="w-5 h-5 flex items-center justify-center rounded hover:bg-slate-200 dark:hover:bg-slate-600 transition-colors"
        @click.stop="emit('toggle-expand', node.key)"
      >
        <ChevronDown v-if="isExpanded()" class="w-4 h-4" />
        <ChevronRight v-else class="w-4 h-4" />
      </button>
      <div v-else class="w-5"></div>

      <div class="relative">
        <div class="w-6 h-6 rounded-md flex items-center justify-center" :class="node.isShadow ? 'bg-slate-100 dark:bg-slate-700' : 'bg-slate-50 dark:bg-slate-700'">
          <component
            :is="node.isShadow ? Link : getNodeIcon(node.nodeType)"
            class="w-3.5 h-3.5"
            :class="node.isShadow ? 'text-slate-400' : 'text-blue-500'"
          />
        </div>
        <div
          v-if="isSelected()"
          class="absolute -top-0.5 -right-0.5 w-2.5 h-2.5 bg-blue-500 rounded-full flex items-center justify-center border-2 border-white dark:border-slate-800"
        >
          <Check class="w-1.5 h-1.5 text-white" />
        </div>
      </div>

      <template v-if="isEditing">
        <input
          ref="editInputRef"
          v-model="editValue"
          class="flex-1 min-w-0 px-2 py-1 border border-blue-300 rounded-md text-sm font-medium bg-white dark:bg-slate-700 text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500"
          @keydown.enter="commitEdit"
          @keydown.escape="cancelEdit"
          @blur="commitEdit"
        />
      </template>
      <span v-else class="flex-1 min-w-0 text-sm font-medium truncate" :class="node.isShadow ? 'opacity-50 italic text-slate-400 dark:text-slate-500' : ''">
        {{ node.title }}
      </span>

      <span v-if="node.isShadow" class="text-[10px] text-slate-400 dark:text-slate-500 px-1.5 py-0.5 bg-slate-100 dark:bg-slate-700 rounded">
        备用
      </span>

      <div v-if="!node.isShadow && !isEditing" class="flex items-center gap-0.5 opacity-0 group-hover:opacity-100 transition-opacity">
        <button
          class="w-6 h-6 flex items-center justify-center rounded hover:bg-slate-200 dark:hover:bg-slate-600 text-slate-400 hover:text-blue-500 transition-colors"
          title="添加下级"
          @click.stop="emit('add-node', node.key)"
        >
          <Plus class="w-3.5 h-3.5" />
        </button>
        <button
          class="w-6 h-6 flex items-center justify-center rounded hover:bg-red-50 dark:hover:bg-red-900/30 text-slate-400 hover:text-red-500 transition-colors"
          title="删除"
          @click.stop="emit('delete-node', node.key)"
        >
          <Trash2 class="w-3.5 h-3.5" />
        </button>
      </div>
    </div>

    <div v-if="node.children && node.children.length > 0 && isExpanded()" class="ml-4 border-l border-slate-100 dark:border-slate-700 pl-3">
      <TreeNode
        v-for="child in node.children"
        :key="child.key"
        :node="child"
        :expanded-keys="expandedKeys"
        @toggle-expand="emit('toggle-expand', $event)"
        @select="emit('select', $event)"
        @add-node="emit('add-node', $event)"
        @delete-node="emit('delete-node', $event)"
      />
    </div>
  </div>

  <Teleport to="body">
    <div
      v-if="contextMenu.visible"
      class="context-menu-container fixed z-50 w-40 bg-white dark:bg-slate-800 rounded-lg shadow-xl border border-slate-200 dark:border-slate-700 py-1"
      :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }"
      @click.stop
      @contextmenu.prevent="closeContextMenu"
    >
      <button
        class="w-full flex items-center gap-2 px-3 py-1.5 text-left text-sm text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-700 transition-colors"
        @click="handleRename"
      >
        <Pencil class="w-3.5 h-3.5" />
        重命名
      </button>
      <button
        class="w-full flex items-center gap-2 px-3 py-1.5 text-left text-sm text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-700 transition-colors"
        @click="handleCopySubtree"
      >
        <Copy class="w-3.5 h-3.5" />
        复制
      </button>
      <div class="h-px bg-slate-200 dark:bg-slate-700 my-1"></div>
      <button
        class="w-full flex items-center gap-2 px-3 py-1.5 text-left text-sm text-red-500 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-900/30 transition-colors"
        @click="handleDeleteSubtree"
      >
        <Trash class="w-3.5 h-3.5" />
        删除
      </button>
    </div>
  </Teleport>
</template>
