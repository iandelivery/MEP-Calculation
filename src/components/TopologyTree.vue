<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { Search } from 'lucide-vue-next';
import { useTopologyStore } from '../stores/topology';
import type { PowerNode } from '../types';
import TreeNode from './TreeNode.vue';

const store = useTopologyStore();
const searchValue = ref('');
const expandedKeys = ref<Set<string>>(new Set(['T1', 'T2', 'BUS1', 'BUS2']));

const filteredTreeData = computed(() => {
  if (!searchValue.value) return store.treeData;

  const filter = (nodes: any[]): any[] => {
    return nodes
      .map((node) => {
        const match = node.title.toLowerCase().includes(searchValue.value.toLowerCase());
        const children = filter(node.children || []);
        if (match || children.length > 0) {
          return { ...node, children };
        }
        return null;
      })
      .filter((node): node is any => node !== null);
  };

  return filter(store.treeData);
});

function toggleExpand(key: string) {
  if (expandedKeys.value.has(key)) {
    expandedKeys.value.delete(key);
  } else {
    expandedKeys.value.add(key);
  }
}

function handleSelect(key: string) {
  const actualId = key.replace('-shadow', '');
  store.updateSelectedNodeId(actualId);
}

function handleAddNode(key: string) {
  const actualId = key.replace('-shadow', '');
  const parentNode = store.nodes[actualId];
  if (!parentNode) return;

  const newNode: Omit<PowerNode, 'id'> = {
    name: `新回路 ${Date.now().toString().slice(-4)}`,
    nodeType: 'PDB_SINGLE',
    parentId: actualId,
    pe: 10,
    kx: 0.7,
    cosPhi: 0.85,
    isFireLoad: false,
    x: parentNode.x + (Math.random() - 0.5) * 100,
    y: parentNode.y + 80,
  };

  expandedKeys.value.add(actualId);
  store.addNode(actualId, newNode);
}

function handleDeleteNode(key: string) {
  const actualId = key.replace('-shadow', '');
  if (actualId === 'T1' || actualId === 'T2') {
    return;
  }
  store.deleteNode(actualId);
}

function expandParentNodes(nodeId: string) {
  const node = store.nodes[nodeId];
  if (node && node.parentId) {
    expandedKeys.value.add(node.parentId);
    expandParentNodes(node.parentId);
  }
}

watch(() => store.selectedNodeId, (newId) => {
  if (newId) {
    expandParentNodes(newId);
  }
});
</script>

<template>
  <div class="h-full flex flex-col bg-white dark:bg-slate-800 transition-colors duration-300">
    <div class="p-3 border-b border-slate-100 dark:border-slate-700 transition-colors duration-300">
      <div class="relative">
        <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400" />
        <input
          v-model="searchValue"
          type="text"
          placeholder="搜索节点..."
          class="w-full pl-9 pr-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 placeholder-slate-400 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all"
        />
      </div>
    </div>

    <div class="flex-1 overflow-auto p-2">
      <div class="space-y-0">
        <TreeNode
          v-for="node in filteredTreeData"
          :key="node.key"
          :node="node"
          :expanded-keys="expandedKeys"
          @toggle-expand="toggleExpand"
          @select="handleSelect"
          @add-node="handleAddNode"
          @delete-node="handleDeleteNode"
        />
      </div>
    </div>
  </div>
</template>
