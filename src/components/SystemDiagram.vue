<script setup lang="ts">
import { computed, onMounted, ref, nextTick, markRaw } from 'vue';
import { VueFlow, useVueFlow, type NodeTypesObject } from '@vue-flow/core';
import { Background } from '@vue-flow/background';
import { Controls } from '@vue-flow/controls';
import { Zap } from 'lucide-vue-next';
import { useTopologyStore } from '../stores/topology';
import ElectricalNode from './ElectricalNode.vue';

const topologyStore = useTopologyStore();
const containerRef = ref<HTMLElement | null>(null);
const { fitView, setCenter, onNodeClick, onNodeDoubleClick, onNodeDragStop } = useVueFlow();

function handleAddTransformer() {
  topologyStore.addTransformer();
}

const nodeTypes: NodeTypesObject = {
  electrical: markRaw(ElectricalNode) as any,
};

const nodes = computed(() => {
  return Object.values(topologyStore.nodes).map((node) => {
    const result = topologyStore.calculationResults[node.id];
    const isSelected = topologyStore.selectedNodeId === node.id;

    return {
      id: node.id,
      type: 'electrical' as const,
      position: { x: node.x, y: node.y },
      data: {
        label: node.name,
        pe: node.pe,
        ic: result?.ic || 0,
        nodeType: node.nodeType,
        isFireLoad: node.isFireLoad,
        isSelected,
      },
    };
  });
});

const edges = computed(() => {
  const edgeList: any[] = [];

  Object.values(topologyStore.nodes).forEach((node) => {
    if (node.parentId) {
      edgeList.push({
        id: `${node.parentId}-${node.id}`,
        source: node.parentId,
        target: node.id,
        type: 'smoothstep',
        style: {
          stroke: '#3b82f6',
          strokeWidth: 2,
        },
      });
    }

    if (node.nodeType === 'PDB_DOUBLE' && node.backupParentId && node.backupParentId !== node.parentId) {
      edgeList.push({
        id: `${node.backupParentId}-${node.id}-backup`,
        source: node.backupParentId,
        target: node.id,
        type: 'smoothstep',
        style: {
          stroke: '#f59e0b',
          strokeWidth: 2,
          strokeDasharray: '5,5',
        },
        animated: true,
      });
    }
  });

  return edgeList;
});

onNodeClick((event) => {
  if (event.node && event.node.id) {
    topologyStore.updateSelectedNodeId(event.node.id);
  }
});

onNodeDoubleClick((event) => {
  if (event.node) {
    setCenter(event.node.position.x, event.node.position.y, { duration: 500, zoom: 1.5 });
  }
});

onNodeDragStop((event) => {
  if (event.node && event.node.position) {
    topologyStore.updateNodeProperty(event.node.id, 'x', event.node.position.x);
    topologyStore.updateNodeProperty(event.node.id, 'y', event.node.position.y);
  }
});

onMounted(() => {
  nextTick(() => {
    if (containerRef.value) {
      containerRef.value.style.height = `${containerRef.value.offsetHeight}px`;
    }
    fitView({ padding: 50 });
  });
});
</script>

<template>
  <div class="w-full h-full flex flex-col">
    <div ref="containerRef" class="flex-1 min-h-[500px]">
      <VueFlow
        :nodes="nodes"
        :edges="edges"
        :node-types="nodeTypes"
        :default-zoom="1"
        :min-zoom="0.2"
        :max-zoom="3"
        class="w-full h-full"
      >
        <Background pattern-color="#94a3b8" :gap="20" />
        <Controls />
      </VueFlow>
    </div>
    
    <div class="h-12 border-t border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 flex items-center justify-center gap-4 px-4">
      <button
        @click="handleAddTransformer"
        class="flex items-center gap-2 px-4 py-2 bg-indigo-500 hover:bg-indigo-600 text-white rounded-lg transition-colors duration-150 text-sm font-medium"
      >
        <Zap class="w-4 h-4" />
        添加变压器
      </button>
    </div>
  </div>
</template>

<style scoped>
:deep(.vue-flow) {
  width: 100%;
  height: 100%;
  min-height: 500px;
}

:deep(.vue-flow__controls) {
  background: white;
  border-radius: 12px;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

:deep(.dark .vue-flow__controls) {
  background: #1e293b;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
}

:deep(.vue-flow__controls-button) {
  border: none;
  border-radius: 8px;
  margin: 4px;
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #64748b;
  transition: all 0.15s ease;
}

:deep(.dark .vue-flow__controls-button) {
  color: #94a3b8;
}

:deep(.vue-flow__controls-button:hover) {
  background: #f1f5f9;
  color: #334155;
}

:deep(.dark .vue-flow__controls-button:hover) {
  background: #334155;
  color: #e2e8f0;
}

:deep(.vue-flow__controls-button:active) {
  background: #e2e8f0;
}

:deep(.dark .vue-flow__controls-button:active) {
  background: #475569;
}

:deep(.vue-flow__edge-path) {
  stroke-linecap: round;
  stroke-linejoin: round;
}

:deep(.dark .vue-flow__background) {
  background-color: #0f172a;
}
</style>
