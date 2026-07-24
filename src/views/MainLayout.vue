<script setup lang="ts">
import { computed, ref, onMounted, nextTick } from 'vue';
import { Database, PlayCircle, Download, ChevronRight, ChevronLeft, FileText, Network, Moon, Sun } from 'lucide-vue-next';
import { useTopologyStore } from '../stores/topology';
import { useColorModeStore } from '../stores/colorMode';
import TopologyTree from '../components/TopologyTree.vue';
import SystemDiagram from '../components/SystemDiagram.vue';
import CalculationReportTable from '../components/CalculationReportTable.vue';
import ElectricalPropertyPanel from '../components/ElectricalPropertyPanel.vue';

const store = useTopologyStore();
const colorModeStore = useColorModeStore();
const mainContentRef = ref<HTMLElement | null>(null);
const activeTab = ref<'diagram' | 'report'>('diagram');
const leftPanelCollapsed = ref(false);
const rightPanelCollapsed = ref(false);

const projectName = '民用建筑电气负荷计算软件';

const breadcrumbItems = computed(() => {
  return store.breadcrumbPath.map((node) => ({
    title: node.name,
    key: node.id,
  }));
});

function handleExportReport() {
  const report = store.exportReport();
  const headers = ['序号', '节点名称', '类型', 'Pe(kW)', 'Kx', 'Cosφ', 'Pc(kW)', 'Qc(kVar)', 'Sc(kVA)', 'Ic(A)', '消防负荷'];
  let csv = headers.join(',') + '\n';

  report.forEach((item, index) => {
    const rowData = [
      index + 1,
      `"${item.name}"`,
      item.nodeType,
      item.pe,
      item.kx,
      item.cosPhi,
      item.pc.toFixed(2),
      item.qc.toFixed(2),
      item.sc.toFixed(2),
      item.ic.toFixed(2),
      item.isFireLoad ? '是' : '否',
    ];
    csv += rowData.join(',') + '\n';
  });

  const blob = new Blob([`\uFEFF${csv}`], { type: 'text/csv;charset=utf-8;' });
  const link = document.createElement('a');
  link.href = URL.createObjectURL(blob);
  link.download = `电气负荷计算报表_${new Date().toISOString().slice(0, 10)}.csv`;
  link.click();
}

onMounted(() => {
  colorModeStore.init();
  nextTick(() => {
    if (mainContentRef.value) {
      const height = mainContentRef.value.offsetHeight;
      mainContentRef.value.style.height = `${height}px`;
    }
  });
});
</script>

<template>
  <div class="h-screen w-screen flex flex-col bg-slate-50 dark:bg-slate-900 transition-colors duration-300">
    <header class="h-14 bg-white dark:bg-slate-800 border-b border-slate-100 dark:border-slate-700 flex items-center justify-between px-6 shadow-sm z-50 flex-shrink-0 transition-colors duration-300">
      <div class="flex items-center gap-6">
        <div class="flex items-center gap-3">
          <div class="w-8 h-8 bg-gradient-to-br from-blue-500 to-blue-600 rounded-lg flex items-center justify-center shadow-md shadow-blue-200 dark:shadow-blue-900/50">
            <Database class="w-4 h-4 text-white" />
          </div>
          <div class="flex flex-col">
            <span class="text-sm font-semibold text-slate-800 dark:text-slate-100">{{ projectName }}</span>
            <span class="text-[10px] text-slate-400 dark:text-slate-500 uppercase tracking-wider">Electrical Load Calculation</span>
          </div>
        </div>

        <div class="h-6 w-px bg-slate-200 dark:bg-slate-600"></div>

        <div class="flex items-center gap-1">
          <span class="text-xs text-slate-500 dark:text-slate-400">工程总变电所</span>
          <ChevronRight class="w-3 h-3 text-slate-400" />
          <template v-for="(item, index) in breadcrumbItems" :key="item.key">
            <span class="text-xs text-slate-600 dark:text-slate-300 font-medium">{{ item.title }}</span>
            <ChevronRight v-if="index < breadcrumbItems.length - 1" class="w-3 h-3 text-slate-400" />
          </template>
        </div>
      </div>

      <div class="flex items-center gap-2">
        <button
          class="flex items-center gap-2 px-4 py-2 bg-blue-500 hover:bg-blue-600 text-white text-sm font-medium rounded-lg transition-all duration-150 shadow-md shadow-blue-200 dark:shadow-blue-900/50 hover:shadow-lg hover:shadow-blue-300 dark:hover:shadow-blue-800/50 active:scale-[0.98]"
          @click="store.executeCalculation"
        >
          <PlayCircle class="w-4 h-4" />
          <span>开始计算</span>
        </button>
        <button
          class="flex items-center gap-2 px-4 py-2 bg-white dark:bg-slate-700 hover:bg-slate-50 dark:hover:bg-slate-600 text-slate-600 dark:text-slate-200 text-sm font-medium rounded-lg border border-slate-200 dark:border-slate-600 transition-all duration-150 hover:border-slate-300 dark:hover:border-slate-500 active:scale-[0.98]"
          @click="handleExportReport"
        >
          <Download class="w-4 h-4" />
          <span>导出报表</span>
        </button>
        <button
          class="flex items-center justify-center w-9 h-9 bg-white dark:bg-slate-700 hover:bg-slate-50 dark:hover:bg-slate-600 text-slate-600 dark:text-slate-200 rounded-lg border border-slate-200 dark:border-slate-600 transition-all duration-150 hover:border-slate-300 dark:hover:border-slate-500 active:scale-[0.98]"
          @click="colorModeStore.toggle"
          :title="colorModeStore.mode === 'dark' ? '切换到亮色模式' : '切换到暗色模式'"
        >
          <Moon v-if="colorModeStore.mode === 'light'" class="w-4 h-4" />
          <Sun v-else class="w-4 h-4" />
        </button>
      </div>
    </header>

    <div class="flex-1 flex overflow-hidden min-h-0">
      <div class="relative">
        <aside
          class="bg-white dark:bg-slate-800 border-r border-slate-100 dark:border-slate-700 flex-shrink-0 overflow-hidden transition-all duration-300"
          :class="leftPanelCollapsed ? 'w-0' : 'w-[280px]'"
        >
          <TopologyTree v-show="!leftPanelCollapsed" />
        </aside>
        
        <button
          class="absolute top-1/2 -translate-y-1/2 translate-x-full z-10 flex items-center justify-center w-6 h-10 bg-slate-100 dark:bg-slate-700 hover:bg-slate-200 dark:hover:bg-slate-600 rounded-r-lg shadow-sm flex-shrink-0 transition-all duration-150 border border-l-0 border-slate-200 dark:border-slate-600 hover:shadow-md"
          :style="{ left: leftPanelCollapsed ? '0px' : 'calc(280px - 24px)' }"
          @click="leftPanelCollapsed = !leftPanelCollapsed"
          :title="leftPanelCollapsed ? '展开左侧面板' : '收起左侧面板'"
        >
          <ChevronRight v-if="leftPanelCollapsed" class="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />
          <ChevronLeft v-else class="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />
        </button>
      </div>

      <main ref="mainContentRef" class="flex-1 flex flex-col overflow-hidden">
        <div class="flex border-b border-slate-100 dark:border-slate-700 bg-white dark:bg-slate-800 transition-colors duration-300">
          <button
            class="flex items-center gap-2 px-5 py-3 text-sm font-medium transition-all duration-150 relative"
            :class="[
              activeTab === 'diagram' ? 'text-blue-600 dark:text-blue-400' : 'text-slate-500 dark:text-slate-400 hover:text-slate-700 dark:hover:text-slate-200'
            ]"
            @click="activeTab = 'diagram'"
          >
            <Network class="w-4 h-4" />
            <span>系统单线图</span>
            <div
              v-if="activeTab === 'diagram'"
              class="absolute bottom-0 left-0 right-0 h-0.5 bg-blue-500 rounded-t"
            ></div>
          </button>
          <button
            class="flex items-center gap-2 px-5 py-3 text-sm font-medium transition-all duration-150 relative"
            :class="[
              activeTab === 'report' ? 'text-blue-600 dark:text-blue-400' : 'text-slate-500 dark:text-slate-400 hover:text-slate-700 dark:hover:text-slate-200'
            ]"
            @click="activeTab = 'report'"
          >
            <FileText class="w-4 h-4" />
            <span>计算报表</span>
            <div
              v-if="activeTab === 'report'"
              class="absolute bottom-0 left-0 right-0 h-0.5 bg-blue-500 rounded-t"
            ></div>
          </button>
        </div>

        <div class="flex-1 min-h-0 overflow-hidden">
          <div v-if="activeTab === 'diagram'" class="h-full">
            <SystemDiagram />
          </div>
          <div v-else class="h-full overflow-auto">
            <CalculationReportTable />
          </div>
        </div>
      </main>

      <div class="relative">
        <aside
          class="flex-shrink-0 overflow-hidden transition-all duration-300"
          :class="rightPanelCollapsed ? 'w-0' : 'w-[320px]'"
        >
          <ElectricalPropertyPanel v-show="!rightPanelCollapsed" />
        </aside>
        
        <button
          class="absolute top-1/2 -translate-y-1/2 -translate-x-full z-10 flex items-center justify-center w-6 h-10 bg-slate-100 dark:bg-slate-700 hover:bg-slate-200 dark:hover:bg-slate-600 rounded-l-lg shadow-sm flex-shrink-0 transition-all duration-150 border border-r-0 border-slate-200 dark:border-slate-600 hover:shadow-md"
          :style="{ right: rightPanelCollapsed ? '0px' : 'calc(320px - 24px)' }"
          @click="rightPanelCollapsed = !rightPanelCollapsed"
          :title="rightPanelCollapsed ? '展开右侧面板' : '收起右侧面板'"
        >
          <ChevronLeft v-if="rightPanelCollapsed" class="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />
          <ChevronRight v-else class="w-3.5 h-3.5 text-slate-500 dark:text-slate-400" />
        </button>
      </div>
    </div>
  </div>
</template>
