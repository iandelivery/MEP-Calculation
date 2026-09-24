import { defineStore } from 'pinia';
import { ref, computed } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { PowerNode, LoadResult, CalculationReportItem } from '../types';
import type { TreeNode as BackendTreeNode, CreateNodeRequest } from '../types/electrical';

function isTauriAvailable(): boolean {
  try {
    return typeof window !== 'undefined' && 'TAURI' in window;
  } catch {
    return false;
  }
}

function safeInvoke<T>(cmd: string, args?: Record<string, any>): Promise<T> {
  return new Promise((resolve, reject) => {
    if (!isTauriAvailable()) {
      reject(new Error('Tauri not available'));
      return;
    }
    invoke<T>(cmd, args).then(resolve).catch(reject);
  });
}

const mockNodes: Record<string, PowerNode> = {
  'T1': {
    id: 'T1',
    name: '1#变压器 1000kVA',
    nodeType: 'transformer',
    parentId: null,
    mark: 'T1',
    pe: 1000,
    kx: 1.0,
    cosPhi: 0.9,
    isFireLoad: false,
    x: 400,
    y: 40,
    rating: { ratedVoltage: 10, ratedCurrent: 57.7, ratedPower: 1000, shortCircuitRating: 16 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'T2': {
    id: 'T2',
    name: '2#变压器 1000kVA',
    nodeType: 'transformer',
    parentId: null,
    mark: 'T2',
    pe: 1000,
    kx: 1.0,
    cosPhi: 0.9,
    isFireLoad: false,
    x: 400,
    y: 380,
    rating: { ratedVoltage: 10, ratedCurrent: 57.7, ratedPower: 1000, shortCircuitRating: 16 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'AP-1': {
    id: 'AP-1',
    name: 'AP-1 照明配电箱',
    nodeType: 'panel',
    parentId: 'T1',
    mark: 'AL1',
    pe: 50,
    kx: 0.7,
    cosPhi: 0.85,
    isFireLoad: false,
    x: 160,
    y: 140,
    panelType: 'distributionBoard',
    supplyMode: 'threePhase',
    isManualOverride: false,
    surgeProtector: null,
    slots: [],
    maxSlotCount: 24,
    repeatCount: 1,
    rating: { ratedVoltage: 0.4, ratedCurrent: 100, ratedPower: 50, shortCircuitRating: 10 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'AP-2': {
    id: 'AP-2',
    name: 'AP-2 动力配电箱',
    nodeType: 'panel',
    parentId: 'T1',
    mark: 'AP2',
    pe: 80,
    kx: 0.65,
    cosPhi: 0.8,
    isFireLoad: false,
    x: 640,
    y: 140,
    panelType: 'switchgear',
    supplyMode: 'threePhase',
    isManualOverride: false,
    surgeProtector: null,
    slots: [],
    maxSlotCount: 24,
    repeatCount: 1,
    rating: { ratedVoltage: 0.4, ratedCurrent: 160, ratedPower: 80, shortCircuitRating: 10 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'AP-3': {
    id: 'AP-3',
    name: 'AP-3 消防配电箱',
    nodeType: 'panel',
    parentId: 'T1',
    primaryParentId: 'T1',
    backupParentId: 'T2',
    mark: 'AP3',
    pe: 60,
    kx: 1.0,
    cosPhi: 0.85,
    isFireLoad: true,
    x: 400,
    y: 280,
    panelType: 'switchgear',
    supplyMode: 'dualSupply',
    isManualOverride: false,
    surgeProtector: null,
    slots: [],
    maxSlotCount: 12,
    repeatCount: 1,
    rating: { ratedVoltage: 0.4, ratedCurrent: 100, ratedPower: 60, shortCircuitRating: 10 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'AP-4': {
    id: 'AP-4',
    name: 'AP-4 空调配电箱',
    nodeType: 'panel',
    parentId: 'T2',
    mark: 'AP4',
    pe: 120,
    kx: 0.6,
    cosPhi: 0.75,
    isFireLoad: false,
    x: 160,
    y: 480,
    panelType: 'distributionBoard',
    supplyMode: 'threePhase',
    isManualOverride: false,
    surgeProtector: null,
    slots: [],
    maxSlotCount: 36,
    repeatCount: 1,
    rating: { ratedVoltage: 0.4, ratedCurrent: 200, ratedPower: 120, shortCircuitRating: 10 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'AP-5': {
    id: 'AP-5',
    name: 'AP-5 水泵房配电箱',
    nodeType: 'panel',
    parentId: 'T2',
    mark: 'AP5',
    pe: 45,
    kx: 0.8,
    cosPhi: 0.85,
    isFireLoad: true,
    x: 640,
    y: 480,
    panelType: 'distributionBoard',
    supplyMode: 'threePhase',
    isManualOverride: false,
    surgeProtector: null,
    slots: [],
    maxSlotCount: 12,
    repeatCount: 1,
    rating: { ratedVoltage: 0.4, ratedCurrent: 80, ratedPower: 45, shortCircuitRating: 10 },
    phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
  },
  'LOAD-1': {
    id: 'LOAD-1',
    name: '照明灯具组',
    nodeType: 'fixture',
    parentId: 'AP-1',
    pe: 30,
    kx: 0.8,
    cosPhi: 0.9,
    isFireLoad: false,
    x: 20,
    y: 100,
    category: 'lighting',
    loadClassificationId: '',
    loadClassificationIds: [],
  },
  'LOAD-2': {
    id: 'LOAD-2',
    name: '插座回路',
    nodeType: 'fixture',
    parentId: 'AP-1',
    pe: 20,
    kx: 0.5,
    cosPhi: 0.8,
    isFireLoad: false,
    x: 20,
    y: 180,
    category: 'socket',
    loadClassificationId: '',
    loadClassificationIds: [],
  },
};

const mockCalculationResults: Record<string, LoadResult> = {
  'T1': { pc: 900, qc: 435, sc: 1000, ic: 1519 },
  'T2': { pc: 900, qc: 435, sc: 1000, ic: 1519 },
  'AP-1': { pc: 35, qc: 22, sc: 41, ic: 62 },
  'AP-2': { pc: 52, qc: 39, sc: 65, ic: 99 },
  'AP-3': { pc: 60, qc: 37, sc: 71, ic: 108 },
  'AP-4': { pc: 72, qc: 60, sc: 94, ic: 143 },
  'AP-5': { pc: 36, qc: 22, sc: 42, ic: 64 },
  'LOAD-1': { pc: 24, qc: 11, sc: 27, ic: 41 },
  'LOAD-2': { pc: 10, qc: 7.5, sc: 12.5, ic: 19 },
};

function mapNodeTypeToFrontend(nodeType: string): PowerNode['nodeType'] {
  switch (nodeType) {
    case 'transformer':
      return 'transformer';
    case 'panel':
      return 'panel';
    case 'fixture':
      return 'fixture';
    default:
      return 'panel';
  }
}

function mapBackendTreeNodeToPowerNode(
  backendNode: BackendTreeNode,
  parentId: string | null,
  xOffset: number = 0,
  yOffset: number = 0,
  level: number = 0
): PowerNode {
  const x = 400 + xOffset + (Math.random() - 0.5) * 50;
  const y = 40 + level * 120 + yOffset;

  const nodeType = mapNodeTypeToFrontend(backendNode.nodeType);

  const baseNode: PowerNode = {
    id: backendNode.id,
    name: backendNode.mark ? `${backendNode.mark} ${backendNode.name}` : backendNode.name,
    nodeType,
    parentId,
    mark: backendNode.mark,
    pe: nodeType === 'transformer' ? 1000 : nodeType === 'panel' ? 50 : 10,
    kx: 0.7,
    cosPhi: 0.85,
    isFireLoad: false,
    x,
    y,
  };

  // Add type-specific default fields
  if (nodeType === 'transformer') {
    baseNode.rating = { ratedVoltage: 10, ratedCurrent: 57.7, ratedPower: 1000, shortCircuitRating: 16 };
    baseNode.phaseInfo = { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 };
  } else if (nodeType === 'panel') {
    baseNode.panelType = 'distributionBoard';
    baseNode.supplyMode = 'threePhase';
    baseNode.isManualOverride = false;
    baseNode.surgeProtector = null;
    baseNode.slots = [];
    baseNode.maxSlotCount = 24;
    baseNode.repeatCount = 1;
    baseNode.rating = { ratedVoltage: 0.4, ratedCurrent: 100, ratedPower: 50, shortCircuitRating: 10 };
    baseNode.phaseInfo = { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 };
  } else if (nodeType === 'fixture') {
    baseNode.category = 'lighting';
    baseNode.loadClassificationId = '';
    baseNode.loadClassificationIds = [];
  }

  return baseNode;
}

export const useTopologyStore = defineStore('topology', () => {
  const nodes = ref<Record<string, PowerNode>>(mockNodes);
  const selectedNodeId = ref<string | null>('T1');
  const calculationResults = ref<Record<string, LoadResult>>(mockCalculationResults);
  const isLoading = ref(false);
  const lastError = ref<string | null>(null);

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
        mark: nodeData.mark || null,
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
      if (nodeData.backupParentId && nodeData.backupParentId !== nodeData.parentId) {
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

  async function fetchTree(): Promise<void> {
    isLoading.value = true;
    lastError.value = null;

    try {
      const backendTree: BackendTreeNode[] = await safeInvoke('get_tree');
      
      const newNodes: Record<string, PowerNode> = {};
      const rootYOffsets: number[] = [];
      
      function traverse(node: BackendTreeNode, parentId: string | null, xOffset: number = 0, yOffset: number = 0, level: number = 0) {
        const powerNode = mapBackendTreeNodeToPowerNode(node, parentId, xOffset, yOffset, level);
        newNodes[node.id] = powerNode;

        if (node.children && node.children.length > 0) {
          const childXSpacing = 200;
          const totalWidth = (node.children.length - 1) * childXSpacing;
          const startXOffset = xOffset - totalWidth / 2;

          node.children.forEach((child, index) => {
            const childX = startXOffset + index * childXSpacing;
            traverse(child, node.id, childX, yOffset, level + 1);
          });
        }
      }

      backendTree.forEach((rootNode, index) => {
        const rootYOffset = index * 350;
        rootYOffsets.push(rootYOffset);
        traverse(rootNode, null, 0, rootYOffset, 0);
      });

      nodes.value = Object.keys(newNodes).length > 0 ? newNodes : mockNodes;
      if (Object.keys(newNodes).length > 0) {
        const firstNodeId = Object.keys(newNodes)[0];
        selectedNodeId.value = firstNodeId;
      }
    } catch (error: any) {
      if (error.message !== 'Tauri not available') {
        lastError.value = error.message || '获取树数据失败';
      }
      console.warn('Backend not available, using mock data:', error);
    } finally {
      isLoading.value = false;
    }
  }

  async function fetchNode(nodeId: string) {
    isLoading.value = true;
    lastError.value = null;

    try {
      return await safeInvoke('get_node', { nodeId });
    } catch (error: any) {
      if (error.message !== 'Tauri not available') {
        lastError.value = error.message || '获取节点数据失败';
      }
      console.warn('Backend not available:', error);
      return null;
    } finally {
      isLoading.value = false;
    }
  }

  async function createNode(request: CreateNodeRequest): Promise<string | null> {
    isLoading.value = true;
    lastError.value = null;

    try {
      const newId: string = await safeInvoke('create_node', { req: request });
      await fetchTree();
      return newId;
    } catch (error: any) {
      if (error.message !== 'Tauri not available') {
        lastError.value = error.message || '创建节点失败';
      }
      console.warn('Backend not available, using mock operation:', error);
      return null;
    } finally {
      isLoading.value = false;
    }
  }

  async function updateNode(nodeId: string, patch: any): Promise<void> {
    isLoading.value = true;
    lastError.value = null;

    try {
      await safeInvoke('update_node', { nodeId, patch });
      await fetchTree();
    } catch (error: any) {
      if (error.message !== 'Tauri not available') {
        lastError.value = error.message || '更新节点失败';
      }
      console.warn('Backend not available, using mock operation:', error);
    } finally {
      isLoading.value = false;
    }
  }

  async function deleteNodeFromBackend(nodeId: string): Promise<void> {
    isLoading.value = true;
    lastError.value = null;

    try {
      await safeInvoke('delete_node', { nodeId });
      await fetchTree();
    } catch (error: any) {
      if (error.message !== 'Tauri not available') {
        lastError.value = error.message || '删除节点失败';
      }
      console.warn('Backend not available, using mock operation:', error);
    } finally {
      isLoading.value = false;
    }
  }

  async function moveNode(nodeId: string, newParentId: string): Promise<void> {
    isLoading.value = true;
    lastError.value = null;

    try {
      await safeInvoke('move_node', { nodeId, newParentId });
      await fetchTree();
    } catch (error: any) {
      if (error.message !== 'Tauri not available') {
        lastError.value = error.message || '移动节点失败';
      }
      console.warn('Backend not available, using mock operation:', error);
    } finally {
      isLoading.value = false;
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

  function updateNodeType(id: string, newType: PowerNode['nodeType']) {
    const nodeData = nodes.value[id];
    if (!nodeData) return;

    if (nodeData.nodeType === newType) return;

    // Transformer is root node, cannot be changed from transformer type
    if (nodeData.nodeType === 'transformer') {
      return;
    }

    // When converting to fixture, children must be re-parented to grandparent
    if (newType === 'fixture') {
      const children = Object.values(nodes.value).filter((child) => child.parentId === id);
      const grandparentId = nodeData.parentId;
      children.forEach((child) => {
        child.parentId = grandparentId || null;
      });
    }

    // Apply type-specific default fields
    if (newType === 'transformer') {
      nodeData.parentId = null;
      nodeData.panelType = undefined;
      nodeData.supplyMode = undefined;
      nodeData.category = undefined;
    } else if (newType === 'panel') {
      if (!nodeData.panelType) nodeData.panelType = 'distributionBoard';
      if (!nodeData.supplyMode) nodeData.supplyMode = 'threePhase';
      if (nodeData.isManualOverride === undefined) nodeData.isManualOverride = false;
      if (!nodeData.surgeProtector) nodeData.surgeProtector = null;
      if (!nodeData.slots) nodeData.slots = [];
      if (!nodeData.maxSlotCount) nodeData.maxSlotCount = 24;
      if (!nodeData.repeatCount) nodeData.repeatCount = 1;
      nodeData.category = undefined;
    } else if (newType === 'fixture') {
      if (!nodeData.category) nodeData.category = 'lighting';
      if (!nodeData.loadClassificationId) nodeData.loadClassificationId = '';
      if (!nodeData.loadClassificationIds) nodeData.loadClassificationIds = [];
      nodeData.panelType = undefined;
      nodeData.supplyMode = undefined;
      nodeData.surgeProtector = undefined;
      nodeData.slots = undefined;
      nodeData.maxSlotCount = undefined;
      nodeData.repeatCount = undefined;
    }

    nodeData.nodeType = newType;
    executeCalculation();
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

  function findNonOverlappingPosition(baseX: number, baseY: number, offsetIndex: number = 0): { x: number; y: number } {
    const NODE_SIZE = 100;
    const SEARCH_STEP = 80;
    const MAX_ATTEMPTS = 20;
    
    for (let attempt = 0; attempt < MAX_ATTEMPTS; attempt++) {
      const angle = (offsetIndex * 60 + attempt * 45) * (Math.PI / 180);
      const distance = SEARCH_STEP * (offsetIndex + 1) + attempt * 30;
      const candidateX = baseX + Math.cos(angle) * distance;
      const candidateY = baseY + Math.sin(angle) * distance;
      
      let overlaps = false;
      for (const existingNode of Object.values(nodes.value)) {
        const dx = Math.abs(existingNode.x - candidateX);
        const dy = Math.abs(existingNode.y - candidateY);
        if (dx < NODE_SIZE && dy < NODE_SIZE) {
          overlaps = true;
          break;
        }
      }
      
      if (!overlaps) {
        return { x: candidateX, y: candidateY };
      }
    }
    
    return { x: baseX + 200 + offsetIndex * 100, y: baseY + 100 + offsetIndex * 80 };
  }

  function copySubtree(parentId: string) {
    const parentNode = nodes.value[parentId];
    if (!parentNode) return;

    const descendants = getAllDescendants(parentId);
    const allNodes = [parentId, ...descendants];
    
    const baseOffset = findNonOverlappingPosition(parentNode.x, parentNode.y, 0);
    const offsetX = baseOffset.x - parentNode.x;
    const offsetY = baseOffset.y - parentNode.y;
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
    const transformerCount = Object.values(nodes.value).filter((node) => node.nodeType === 'transformer').length + 1;
    const newId = `T${transformerCount}`;
    
    const basePos = findNonOverlappingPosition(400, 30 + (transformerCount - 1) * 350, transformerCount - 1);
    
    nodes.value[newId] = {
      id: newId,
      name: `${transformerCount}#变压器 1000kVA`,
      nodeType: 'transformer',
      parentId: null,
      mark: `T${transformerCount}`,
      pe: 1000,
      kx: 1.0,
      cosPhi: 0.9,
      isFireLoad: false,
      x: basePos.x,
      y: basePos.y,
      rating: { ratedVoltage: 10, ratedCurrent: 57.7, ratedPower: 1000, shortCircuitRating: 16 },
      phaseInfo: { phase: 'ABC', imbalanceRatio: 0, loadA: 0, loadB: 0, loadC: 0 },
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
    isLoading,
    lastError,
    updateSelectedNodeId,
    updateNodeProperty,
    executeCalculation,
    exportReport,
    addNode,
    deleteNode,
    renameNode,
    updateNodeType,
    copySubtree,
    deleteSubtree,
    addTransformer,
    fetchTree,
    fetchNode,
    createNode,
    updateNode,
    deleteNodeFromBackend,
    moveNode,
  };
});
