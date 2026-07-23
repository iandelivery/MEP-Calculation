import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import type { PowerNode, LoadResult, CalculationReportItem } from '../types';

const mockNodes: Record<string, PowerNode> = {
  'T1': {
    id: 'T1',
    name: '1#变压器 1000kVA',
    nodeType: 'TRANSFORMER',
    parentId: null,
    pe: 1000,
    kx: 1.0,
    cosPhi: 0.9,
    isFireLoad: false,
    x: 400,
    y: 30,
  },
  'T2': {
    id: 'T2',
    name: '2#变压器 1000kVA',
    nodeType: 'TRANSFORMER',
    parentId: null,
    pe: 1000,
    kx: 1.0,
    cosPhi: 0.9,
    isFireLoad: false,
    x: 400,
    y: 380,
  },
  'BUS1': {
    id: 'BUS1',
    name: '1#低压母线',
    nodeType: 'BUS_BAR',
    parentId: 'T1',
    pe: 800,
    kx: 0.8,
    cosPhi: 0.85,
    isFireLoad: false,
    x: 400,
    y: 100,
  },
  'BUS2': {
    id: 'BUS2',
    name: '2#低压母线',
    nodeType: 'BUS_BAR',
    parentId: 'T2',
    pe: 800,
    kx: 0.8,
    cosPhi: 0.85,
    isFireLoad: false,
    x: 400,
    y: 450,
  },
  'AP-1': {
    id: 'AP-1',
    name: 'AP-1 照明配电箱',
    nodeType: 'PDB_SINGLE',
    parentId: 'BUS1',
    pe: 50,
    kx: 0.7,
    cosPhi: 0.85,
    isFireLoad: false,
    x: 150,
    y: 100,
  },
  'AP-2': {
    id: 'AP-2',
    name: 'AP-2 动力配电箱',
    nodeType: 'PDB_SINGLE',
    parentId: 'BUS1',
    pe: 80,
    kx: 0.65,
    cosPhi: 0.8,
    isFireLoad: false,
    x: 650,
    y: 100,
  },
  'AP-3': {
    id: 'AP-3',
    name: 'AP-3 消防配电箱',
    nodeType: 'PDB_DOUBLE',
    parentId: 'BUS1',
    primaryParentId: 'BUS1',
    backupParentId: 'BUS2',
    pe: 60,
    kx: 1.0,
    cosPhi: 0.85,
    isFireLoad: true,
    x: 400,
    y: 250,
  },
  'AP-4': {
    id: 'AP-4',
    name: 'AP-4 空调配电箱',
    nodeType: 'PDB_SINGLE',
    parentId: 'BUS2',
    pe: 120,
    kx: 0.6,
    cosPhi: 0.75,
    isFireLoad: false,
    x: 150,
    y: 450,
  },
  'AP-5': {
    id: 'AP-5',
    name: 'AP-5 水泵房配电箱',
    nodeType: 'PDB_SINGLE',
    parentId: 'BUS2',
    pe: 45,
    kx: 0.8,
    cosPhi: 0.85,
    isFireLoad: true,
    x: 650,
    y: 450,
  },
  'LOAD-1': {
    id: 'LOAD-1',
    name: '照明灯具组',
    nodeType: 'LOAD',
    parentId: 'AP-1',
    pe: 30,
    kx: 0.8,
    cosPhi: 0.9,
    isFireLoad: false,
    x: 30,
    y: 70,
  },
  'LOAD-2': {
    id: 'LOAD-2',
    name: '插座回路',
    nodeType: 'LOAD',
    parentId: 'AP-1',
    pe: 20,
    kx: 0.5,
    cosPhi: 0.8,
    isFireLoad: false,
    x: 30,
    y: 130,
  },
};

const mockCalculationResults: Record<string, LoadResult> = {
  'T1': { pc: 900, qc: 435, sc: 1000, ic: 1519 },
  'T2': { pc: 900, qc: 435, sc: 1000, ic: 1519 },
  'BUS1': { pc: 640, qc: 413, sc: 776, ic: 1180 },
  'BUS2': { pc: 640, qc: 413, sc: 776, ic: 1180 },
  'AP-1': { pc: 35, qc: 22, sc: 41, ic: 62 },
  'AP-2': { pc: 52, qc: 39, sc: 65, ic: 99 },
  'AP-3': { pc: 60, qc: 37, sc: 71, ic: 108 },
  'AP-4': { pc: 72, qc: 60, sc: 94, ic: 143 },
  'AP-5': { pc: 36, qc: 22, sc: 42, ic: 64 },
  'LOAD-1': { pc: 24, qc: 11, sc: 27, ic: 41 },
  'LOAD-2': { pc: 10, qc: 7.5, sc: 12.5, ic: 19 },
};

export const useTopologyStore = defineStore('topology', () => {
  const nodes = ref<Record<string, PowerNode>>(mockNodes);
  const selectedNodeId = ref<string | null>('BUS1');
  const calculationResults = ref<Record<string, LoadResult>>(mockCalculationResults);

  const selectedNode = computed(() => {
    if (!selectedNodeId.value) return null;
    return nodes.value[selectedNodeId.value] || null;
  });

  const selectedNodeResult = computed(() => {
    if (!selectedNodeId.value) return null;
    return calculationResults.value[selectedNodeId.value] || null;
  });

  const breadcrumbPath = computed(() => {
    if (!selectedNodeId.value) return [];
    const path: PowerNode[] = [];
    let currentId: string | null = selectedNodeId.value;
    while (currentId) {
      const nodeDataItem: PowerNode | undefined = nodes.value[currentId];
      if (!nodeDataItem) break;
      path.unshift(nodeDataItem);
      currentId = nodeDataItem.parentId;
    }
    return path;
  });

  const treeData = computed(() => {
    const tree: { [key: string]: any } = {};
    const rootNodes: any[] = [];

    Object.values(nodes.value).forEach((nodeData) => {
      tree[nodeData.id] = {
        title: nodeData.name,
        key: nodeData.id,
        isShadow: false,
        nodeType: nodeData.nodeType,
        children: [],
      };
    });

    Object.values(nodes.value).forEach((nodeData) => {
      const nodeDataItem = tree[nodeData.id];
      if (nodeData.parentId && tree[nodeData.parentId]) {
        tree[nodeData.parentId].children.push(nodeDataItem);
      } else {
        rootNodes.push(nodeDataItem);
      }
    });

    Object.values(nodes.value).forEach((nodeData) => {
      if (nodeData.nodeType === 'PDB_DOUBLE' && nodeData.backupParentId && nodeData.backupParentId !== nodeData.parentId) {
        const shadowNode = {
          ...tree[nodeData.id],
          key: `${nodeData.id}-shadow`,
          isShadow: true,
          title: `${nodeData.name} (备用路径)`,
        };
        if (tree[nodeData.backupParentId]) {
          tree[nodeData.backupParentId].children.push(shadowNode);
        }
      }
    });

    return rootNodes;
  });

  function updateSelectedNodeId(id: string | null) {
    selectedNodeId.value = id;
  }

  function updateNodeProperty(id: string, key: keyof PowerNode, value: any) {
    if (nodes.value[id]) {
      (nodes.value[id] as Record<string, any>)[key] = value;
    }
  }

  function executeCalculation() {
    const newResults: Record<string, LoadResult> = {};
    
    Object.values(nodes.value).forEach((nodeData) => {
      const pc = nodeData.pe * nodeData.kx;
      const qc = pc * Math.tan(Math.acos(nodeData.cosPhi));
      const sc = pc / nodeData.cosPhi;
      const ic = sc / (0.4 * Math.sqrt(3)) * 1000;

      newResults[nodeData.id] = {
        pc: Math.round(pc * 100) / 100,
        qc: Math.round(qc * 100) / 100,
        sc: Math.round(sc * 100) / 100,
        ic: Math.round(ic * 100) / 100,
      };
    });

    calculationResults.value = newResults;
  }

  function exportReport(): CalculationReportItem[] {
    return Object.values(nodes.value).map((nodeData) => {
      const result = calculationResults.value[nodeData.id] || { pc: 0, qc: 0, sc: 0, ic: 0 };
      return {
        id: nodeData.id,
        name: nodeData.name,
        nodeType: nodeData.nodeType,
        pe: nodeData.pe,
        kx: nodeData.kx,
        cosPhi: nodeData.cosPhi,
        pc: result.pc,
        qc: result.qc,
        sc: result.sc,
        ic: result.ic,
        isFireLoad: nodeData.isFireLoad,
      };
    });
  }

  function addNode(parentId: string, node: Omit<PowerNode, 'id'>) {
    const newId = `${parentId}-${Date.now()}`;
    nodes.value[newId] = { ...node, id: newId };
  }

  function deleteNode(id: string) {
    const nodeData = nodes.value[id];
    if (!nodeData) return;

    Object.values(nodes.value).forEach((child) => {
      if (child.parentId === id) {
        child.parentId = nodeData.parentId || null;
      }
    });

    delete nodes.value[id];
  }

  function renameNode(id: string, newName: string) {
    if (nodes.value[id]) {
      nodes.value[id].name = newName;
    }
  }

  function getAllDescendants(parentId: string): string[] {
    const descendants: string[] = [];
    const queue: string[] = [parentId];
    
    while (queue.length > 0) {
      const currentId = queue.shift()!;
      if (currentId !== parentId) {
        descendants.push(currentId);
      }
      const children = Object.values(nodes.value)
        .filter((node) => node.parentId === currentId)
        .map((node) => node.id);
      queue.push(...children);
    }
    
    return descendants;
  }

  function copySubtree(parentId: string) {
    const parentNode = nodes.value[parentId];
    if (!parentNode) return;

    const descendants = getAllDescendants(parentId);
    const allNodes = [parentId, ...descendants];
    
    const offsetX = (Math.random() - 0.5) * 150;
    const offsetY = (Math.random() - 0.5) * 150;
    const timestamp = Date.now();
    const idMap: Record<string, string> = {};
    
    allNodes.forEach((nodeId) => {
      const node = nodes.value[nodeId];
      const newId = `${nodeId}-copy-${timestamp}`;
      idMap[nodeId] = newId;
      
      let newParentId = node.parentId;
      if (newParentId && idMap[newParentId]) {
        newParentId = idMap[newParentId];
      }
      
      nodes.value[newId] = {
        ...node,
        id: newId,
        name: `${node.name} (副本)`,
        parentId: newParentId,
        x: node.x + offsetX,
        y: node.y + offsetY,
      };
    });
  }

  function deleteSubtree(parentId: string) {
    const descendants = getAllDescendants(parentId);
    const allNodes = [parentId, ...descendants];
    
    allNodes.forEach((nodeId) => {
      delete nodes.value[nodeId];
    });
    
    if (parentId === selectedNodeId.value) {
      selectedNodeId.value = null;
    }
  }

  function addTransformer() {
    const transformerCount = Object.values(nodes.value).filter((node) => node.nodeType === 'TRANSFORMER').length + 1;
    const newId = `T${transformerCount}`;
    
    nodes.value[newId] = {
      id: newId,
      name: `${transformerCount}#变压器 1000kVA`,
      nodeType: 'TRANSFORMER',
      parentId: null,
      pe: 1000,
      kx: 1.0,
      cosPhi: 0.9,
      isFireLoad: false,
      x: 400,
      y: 30 + (transformerCount - 1) * 350,
    };

    const busId = `BUS${transformerCount}`;
    nodes.value[busId] = {
      id: busId,
      name: `${transformerCount}#低压母线`,
      nodeType: 'BUS_BAR',
      parentId: newId,
      pe: 800,
      kx: 0.8,
      cosPhi: 0.85,
      isFireLoad: false,
      x: 400,
      y: 100 + (transformerCount - 1) * 350,
    };
  }

  return {
    nodes,
    selectedNodeId,
    calculationResults,
    selectedNode,
    selectedNodeResult,
    breadcrumbPath,
    treeData,
    updateSelectedNodeId,
    updateNodeProperty,
    executeCalculation,
    exportReport,
    addNode,
    deleteNode,
    renameNode,
    copySubtree,
    deleteSubtree,
    addTransformer,
  };
});
