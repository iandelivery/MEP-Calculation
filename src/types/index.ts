import type {
  PanelType,
  PanelSupplyMode,
  FixtureType,
  PhaseInfo,
  Rating,
  SurgeProtector,
  PanelSlot,
} from './electrical';

export type NodeType = 'transformer' | 'panel' | 'fixture';

// Re-export enum types for convenience
export type { PanelType, PanelSupplyMode, FixtureType };

export interface PowerNode {
  id: string;
  name: string;
  nodeType: NodeType;
  parentId: string | null;
  primaryParentId?: string;
  backupParentId?: string;
  x: number;
  y: number;

  // Common load calc fields (used by all types)
  pe: number;
  kx: number;
  cosPhi: number;
  isFireLoad: boolean;

  // Mark (identifier code, e.g. "T1", "AL1")
  mark?: string | null;

  // --- Transformer & Panel shared ---
  phaseInfo?: PhaseInfo;
  rating?: Rating;

  // --- Panel-specific ---
  panelType?: PanelType;
  supplyMode?: PanelSupplyMode;
  isManualOverride?: boolean;
  surgeProtector?: SurgeProtector | null;
  slots?: PanelSlot[];
  maxSlotCount?: number;
  repeatCount?: number;

  // --- Fixture-specific ---
  category?: FixtureType;
  loadClassificationId?: string;
  loadClassificationIds?: string[];
}

export interface LoadResult {
  pc: number;
  qc: number;
  sc: number;
  ic: number;
}

export interface CalculationReportItem {
  id: string;
  name: string;
  nodeType: NodeType;
  pe: number;
  kx: number;
  cosPhi: number;
  pc: number;
  qc: number;
  sc: number;
  ic: number;
  isFireLoad: boolean;
}

export interface TreeDataNode {
  title: string;
  key: string;
  isShadow?: boolean;
  nodeType?: NodeType;
  mark?: string | null;
  icon?: string;
  children?: TreeDataNode[];
}

// Enum option labels for UI dropdowns
export const PANEL_TYPE_OPTIONS: { value: PanelType; label: string }[] = [
  { value: 'switchgear', label: '开关柜' },
  { value: 'distributionBoard', label: '配电箱' },
  { value: 'consumerUnit', label: '终端配电箱' },
  { value: 'junctionBox', label: '接线箱' },
];

export const PANEL_SUPPLY_MODE_OPTIONS: { value: PanelSupplyMode; label: string }[] = [
  { value: 'singlePhase', label: '单相供电' },
  { value: 'threePhase', label: '三相供电' },
  { value: 'dualSupply', label: '双电源供电' },
];

export const FIXTURE_TYPE_OPTIONS: { value: FixtureType; label: string }[] = [
  { value: 'lighting', label: '照明' },
  { value: 'socket', label: '插座' },
  { value: 'motor', label: '电动机' },
  { value: 'shutter', label: '防火卷帘' },
  { value: 'emergencyLighting', label: '应急照明' },
  { value: 'chargingPoint', label: '充电桩' },
  { value: 'outdoorLighting', label: '室外照明' },
  { value: 'spare', label: '备用回路' },
];

export const NODE_TYPE_OPTIONS: { value: NodeType; label: string }[] = [
  { value: 'transformer', label: '变压器' },
  { value: 'panel', label: '配电箱' },
  { value: 'fixture', label: '用电设备' },
];
