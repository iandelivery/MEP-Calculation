<script setup lang="ts">
import { computed, ref } from 'vue';
import { RefreshCw, Download } from 'lucide-vue-next';
import { useTopologyStore } from '../stores/topology';
import type { CalculationReportItem, NodeType } from '../types';

const store = useTopologyStore();
const sortKey = ref<keyof CalculationReportItem | null>(null);
const sortOrder = ref<'asc' | 'desc'>('asc');

const reportData = computed(() => {
  return store.exportReport();
});

function getNodeTypeLabel(nodeType: NodeType): string {
  switch (nodeType) {
    case 'TRANSFORMER':
      return '变压器';
    case 'BUS_BAR':
      return '母线';
    case 'PDB_SINGLE':
      return '单电源配电箱';
    case 'PDB_DOUBLE':
      return '双电源切换箱';
    case 'LOAD':
      return '用电负荷';
    default:
      return '未知';
  }
}

function getNodeTypeClass(nodeType: NodeType): string {
  switch (nodeType) {
    case 'TRANSFORMER':
      return 'bg-indigo-50 dark:bg-indigo-900/30 text-indigo-600 dark:text-indigo-400';
    case 'BUS_BAR':
      return 'bg-green-50 dark:bg-green-900/30 text-green-600 dark:text-green-400';
    case 'PDB_SINGLE':
      return 'bg-blue-50 dark:bg-blue-900/30 text-blue-600 dark:text-blue-400';
    case 'PDB_DOUBLE':
      return 'bg-amber-50 dark:bg-amber-900/30 text-amber-600 dark:text-amber-400';
    case 'LOAD':
      return 'bg-purple-50 dark:bg-purple-900/30 text-purple-600 dark:text-purple-400';
    default:
      return 'bg-slate-50 dark:bg-slate-700 text-slate-600 dark:text-slate-300';
  }
}

function handleSort(key: keyof CalculationReportItem) {
  if (sortKey.value === key) {
    sortOrder.value = sortOrder.value === 'asc' ? 'desc' : 'asc';
  } else {
    sortKey.value = key;
    sortOrder.value = 'asc';
  }
}

const sortedData = computed(() => {
  const data = [...reportData.value];
  if (sortKey.value) {
    data.sort((a, b) => {
      const aVal = a[sortKey.value!];
      const bVal = b[sortKey.value!];
      if (typeof aVal === 'number' && typeof bVal === 'number') {
        return sortOrder.value === 'asc' ? aVal - bVal : bVal - aVal;
      }
      return 0;
    });
  }
  return data;
});

const summaryData = computed(() => {
  const data = reportData.value;
  return {
    pe: data.reduce((sum, item) => sum + item.pe, 0),
    pc: data.reduce((sum, item) => sum + item.pc, 0),
    qc: data.reduce((sum, item) => sum + item.qc, 0),
    sc: data.reduce((sum, item) => sum + item.sc, 0),
    ic: data.reduce((sum, item) => sum + item.ic, 0),
  };
});

function handleExport() {
  const headers = ['序号', '节点名称', '类型', 'Pe(kW)', 'Kx', 'Cosφ', 'Pc(kW)', 'Qc(kVar)', 'Sc(kVA)', 'Ic(A)', '消防负荷'];
  let csv = headers.join(',') + '\n';

  sortedData.value.forEach((row, index) => {
    const rowData = [
      index + 1,
      `"${row.name}"`,
      getNodeTypeLabel(row.nodeType),
      row.pe,
      row.kx,
      row.cosPhi,
      row.pc.toFixed(2),
      row.qc.toFixed(2),
      row.sc.toFixed(2),
      row.ic.toFixed(2),
      row.isFireLoad ? '是' : '否',
    ];
    csv += rowData.join(',') + '\n';
  });

  csv += '\n';
  csv += ['合计', '', '', summaryData.value.pe.toFixed(2), '', '', summaryData.value.pc.toFixed(2), summaryData.value.qc.toFixed(2), summaryData.value.sc.toFixed(2), summaryData.value.ic.toFixed(2), ''].join(',') + '\n';

  const blob = new Blob([`\uFEFF${csv}`], { type: 'text/csv;charset=utf-8;' });
  const link = document.createElement('a');
  link.href = URL.createObjectURL(blob);
  link.download = `电气负荷计算报表_${new Date().toISOString().slice(0, 10)}.csv`;
  link.click();
}

function handleRefresh() {
  store.executeCalculation();
}
</script>

<template>
  <div class="h-full flex flex-col bg-white dark:bg-slate-800 transition-colors duration-300 p-4">
    <div class="flex items-center justify-between mb-4">
      <div>
        <h3 class="text-lg font-semibold text-slate-800 dark:text-slate-100">GB51348 计算负荷汇总表</h3>
        <p class="text-xs text-slate-500 dark:text-slate-400 mt-1">依据《民用建筑电气设计标准》GB 51348-2019</p>
      </div>
      <div class="flex items-center gap-2">
        <button
          class="flex items-center gap-1.5 px-3 py-1.5 bg-white dark:bg-slate-700 hover:bg-slate-50 dark:hover:bg-slate-600 text-slate-600 dark:text-slate-200 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-600 transition-all duration-150 hover:border-slate-300 dark:hover:border-slate-500 active:scale-[0.98]"
          @click="handleRefresh"
        >
          <RefreshCw class="w-3.5 h-3.5" />
          <span>刷新计算</span>
        </button>
        <button
          class="flex items-center gap-1.5 px-3 py-1.5 bg-blue-500 hover:bg-blue-600 text-white text-xs font-medium rounded-lg transition-all duration-150 shadow-md shadow-blue-200 dark:shadow-blue-900/50 hover:shadow-lg hover:shadow-blue-300 dark:hover:shadow-blue-800/50 active:scale-[0.98]"
          @click="handleExport"
        >
          <Download class="w-3.5 h-3.5" />
          <span>导出报表</span>
        </button>
      </div>
    </div>

    <div class="flex-1 overflow-auto">
      <div class="min-w-[1000px]">
        <table class="w-full text-sm border-collapse">
          <thead>
            <tr class="bg-slate-50 dark:bg-slate-700/50">
              <th class="px-3 py-2 text-left font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 sticky left-0 z-10 bg-slate-50 dark:bg-slate-700/50">序号</th>
              <th class="px-3 py-2 text-left font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 sticky left-[60px] z-10 bg-slate-50 dark:bg-slate-700/50">节点名称</th>
              <th class="px-3 py-2 text-left font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700">类型</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('pe')">Pe (kW)</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('kx')">Kx</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('cosPhi')">Cosφ</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('pc')">Pc (kW)</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('qc')">Qc (kVar)</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('sc')">Sc (kVA)</th>
              <th class="px-3 py-2 text-right font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700 cursor-pointer hover:bg-slate-100 dark:hover:bg-slate-600" @click="handleSort('ic')">Ic (A)</th>
              <th class="px-3 py-2 text-center font-semibold text-slate-600 dark:text-slate-300 border-b border-slate-200 dark:border-slate-700">消防负荷</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="(row, index) in sortedData"
              :key="row.id"
              class="hover:bg-slate-50 dark:hover:bg-slate-700/50 transition-colors"
            >
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 sticky left-0 bg-white dark:bg-slate-800 text-slate-600 dark:text-slate-300">{{ index + 1 }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 sticky left-[60px] bg-white dark:bg-slate-800 font-medium text-slate-700 dark:text-slate-200">{{ row.name }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700">
                <span class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium" :class="getNodeTypeClass(row.nodeType)">
                  {{ getNodeTypeLabel(row.nodeType) }}
                </span>
              </td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right text-slate-600 dark:text-slate-300">{{ row.pe }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right text-slate-600 dark:text-slate-300">{{ row.kx.toFixed(2) }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right text-slate-600 dark:text-slate-300">{{ row.cosPhi.toFixed(2) }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right" :class="row.isFireLoad ? 'text-red-500 font-medium' : 'text-slate-600 dark:text-slate-300'">
                {{ row.pc.toFixed(2) }}
              </td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right text-slate-600 dark:text-slate-300">{{ row.qc.toFixed(2) }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right text-slate-600 dark:text-slate-300">{{ row.sc.toFixed(2) }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-right text-slate-600 dark:text-slate-300">{{ row.ic.toFixed(2) }}</td>
              <td class="px-3 py-2 border-b border-slate-100 dark:border-slate-700 text-center">
                <span
                  class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium"
                  :class="row.isFireLoad ? 'bg-red-50 dark:bg-red-900/30 text-red-600 dark:text-red-400' : 'bg-slate-50 dark:bg-slate-700 text-slate-500 dark:text-slate-400'"
                >
                  {{ row.isFireLoad ? '是' : '否' }}
                </span>
              </td>
            </tr>
          </tbody>
          <tfoot>
            <tr class="bg-blue-50 dark:bg-blue-900/30">
              <td class="px-3 py-2 font-semibold text-slate-700 dark:text-slate-200" colspan="3">合计</td>
              <td class="px-3 py-2 text-right font-semibold text-blue-600 dark:text-blue-400">{{ summaryData.pe.toFixed(2) }}</td>
              <td class="px-3 py-2 text-right"></td>
              <td class="px-3 py-2 text-right"></td>
              <td class="px-3 py-2 text-right font-semibold text-blue-600 dark:text-blue-400">{{ summaryData.pc.toFixed(2) }}</td>
              <td class="px-3 py-2 text-right font-semibold text-blue-600 dark:text-blue-400">{{ summaryData.qc.toFixed(2) }}</td>
              <td class="px-3 py-2 text-right font-semibold text-blue-600 dark:text-blue-400">{{ summaryData.sc.toFixed(2) }}</td>
              <td class="px-3 py-2 text-right font-semibold text-blue-600 dark:text-blue-400">{{ summaryData.ic.toFixed(2) }}</td>
              <td class="px-3 py-2 text-center"></td>
            </tr>
          </tfoot>
        </table>
      </div>
    </div>

    <div class="mt-4 pt-3 border-t border-slate-100 dark:border-slate-700 flex items-center justify-between text-xs text-slate-500 dark:text-slate-400">
      <span>注：Pe=设备容量，Pc=计算有功功率，Qc=计算无功功率，Sc=计算视在功率，Ic=计算电流</span>
      <span>单位：kW、kVar、kVA、A</span>
    </div>
  </div>
</template>
