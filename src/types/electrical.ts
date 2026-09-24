export type NodeType = 'transformer' | 'panel' | 'fixture';

export type PanelType = 'switchgear' | 'distributionBoard' | 'consumerUnit' | 'junctionBox';

export type PanelSupplyMode = 'singlePhase' | 'threePhase' | 'dualSupply';

export type FixtureType = 'lighting' | 'socket' | 'motor' | 'shutter' | 'emergencyLighting' | 'chargingPoint' | 'outdoorLighting' | 'spare';

export interface LoadCalculation {
  pe: number;
  kx: number;
  cosPhi: number;
  pc: number;
  qc: number;
  sc: number;
  ic: number;
}

export interface FixtureLoad {
  pe: number;
  kx: number;
  cosPhi: number;
  isFireLoad: boolean;
}

export interface PhaseInfo {
  phase: 'A' | 'B' | 'C' | 'AB' | 'BC' | 'CA' | 'ABC';
  imbalanceRatio: number;
  loadA: number;
  loadB: number;
  loadC: number;
}

export interface Rating {
  ratedVoltage: number;
  ratedCurrent: number;
  ratedPower: number;
  shortCircuitRating: number;
}

export interface SurgeProtector {
  id: string;
  type: string;
  rating: number;
  voltageProtectionLevel: number;
}

export interface PanelSlot {
  index: number;
  circuitId: string | null;
  phase: 'A' | 'B' | 'C';
  isUsed: boolean;
}

export interface TreeNode {
  nodeType: NodeType;
  id: string;
  name: string;
  mark: string | null;
  children: TreeNode[];
}

export interface TransformerData {
  nodeType: 'transformer';
  id: string;
  name: string;
  mark: string | null;
  loadCalc: LoadCalculation;
  phaseInfo: PhaseInfo;
  rating: Rating;
}

export interface PanelData {
  nodeType: 'panel';
  id: string;
  name: string;
  mark: string | null;
  type: PanelType;
  supplyMode: PanelSupplyMode;
  isManualOverride: boolean;
  loadCalc: LoadCalculation;
  phaseInfo: PhaseInfo;
  rating: Rating;
  surgeProtector: SurgeProtector | null;
  slots: PanelSlot[];
  maxSlotCount: number;
  repeatCount: number;
}

export interface FixtureData {
  nodeType: 'fixture';
  id: string;
  name: string;
  category: FixtureType;
  loadClassificationId: string;
  loadClassificationIds: string[];
  loadCalc: FixtureLoad;
}

export type NodeData = TransformerData | PanelData | FixtureData;

export interface CreateNodeRequest {
  nodeType: NodeType;
  parentId: string | null;
  name: string;
  mark: string | null;
}

export type PatchNode =
  | { nodeType: 'transformer'; name?: string; mark?: string; loadCalc?: LoadCalculation; phaseInfo?: PhaseInfo; rating?: Rating }
  | { nodeType: 'panel'; name?: string; mark?: string; type?: PanelType; supplyMode?: PanelSupplyMode; isManualOverride?: boolean; loadCalc?: LoadCalculation; phaseInfo?: PhaseInfo; rating?: Rating; surgeProtector?: SurgeProtector | null; slots?: PanelSlot[]; maxSlotCount?: number; repeatCount?: number }
  | { nodeType: 'fixture'; name?: string; category?: FixtureType; loadClassificationId?: string; loadCalc?: FixtureLoad; loadClassificationIds?: string[] };

export interface PanelDirectChildren {
  panels: PanelData[];
  fixtures: FixtureData[];
}

export interface ProjectSummary {
  schemaVersion: string;
  transformerCount: number;
  panelCount: number;
  fixtureCount: number;
  circuitCount: number;
  loadClassificationCount: number;
  wireTypeCount: number;
  conduitTypeCount: number;
  cableTrayCount: number;
  totalPe: number;
}