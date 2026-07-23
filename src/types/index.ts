export type NodeType = 
  | 'TRANSFORMER'
  | 'BUS_BAR'
  | 'PDB_SINGLE'
  | 'PDB_DOUBLE'
  | 'LOAD';

export interface PowerNode {
  id: string;
  name: string;
  nodeType: NodeType;
  parentId: string | null;
  primaryParentId?: string;
  backupParentId?: string;
  pe: number;
  kx: number;
  cosPhi: number;
  isFireLoad: boolean;
  x: number;
  y: number;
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
  icon?: string;
  children?: TreeDataNode[];
}
