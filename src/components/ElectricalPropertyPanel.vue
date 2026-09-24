<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { AlertTriangle, Link, Pencil } from 'lucide-vue-next';
import { useTopologyStore } from '../stores/topology';
import type { PowerNode, PanelType, PanelSupplyMode, FixtureType } from '../types';
import { PANEL_TYPE_OPTIONS, PANEL_SUPPLY_MODE_OPTIONS, FIXTURE_TYPE_OPTIONS, NODE_TYPE_OPTIONS } from '../types';

const store = useTopologyStore();

const node = computed(() => store.selectedNode);
const result = computed(() => store.selectedNodeResult);

const isEditingName = ref(false);
const editNameValue = ref('');

function startEditName() {
  if (!node.value || isShadowMode.value) return;
  isEditingName.value = true;
  editNameValue.value = node.value.name;
  setTimeout(() => {
    const input = document.querySelector('.edit-name-input') as HTMLInputElement;
    input?.focus();
    input?.select();
  }, 50);
}

function commitEditName() {
  if (editNameValue.value.trim() && store.selectedNodeId) {
    store.renameNode(store.selectedNodeId, editNameValue.value.trim());
  }
  isEditingName.value = false;
}

function cancelEditName() {
  isEditingName.value = false;
}

const isShadowMode = computed(() => {
  const selectedId = store.selectedNodeId;
  if (!selectedId) return false;
  const nodeData = store.nodes[selectedId];
  return !!nodeData?.backupParentId;
});

const displayValues = ref({
  pc: 0,
  qc: 0,
  sc: 0,
  ic: 0,
});

watch(result, (newResult) => {
  if (newResult) {
    animateNumber('pc', newResult.pc);
    animateNumber('qc', newResult.qc);
    animateNumber('sc', newResult.sc);
    animateNumber('ic', newResult.ic);
  }
}, { immediate: true });

function animateNumber(key: keyof typeof displayValues.value, target: number) {
  const start = displayValues.value[key];
  const duration = 500;
  const startTime = performance.now();

  function update(currentTime: number) {
    const elapsed = currentTime - startTime;
    const progress = Math.min(elapsed / duration, 1);
    const easeProgress = 1 - Math.pow(1 - progress, 3);

    displayValues.value[key] = start + (target - start) * easeProgress;

    if (progress < 1) {
      requestAnimationFrame(update);
    }
  }

  requestAnimationFrame(update);
}

function handleFieldChange(key: keyof PowerNode, value: any) {
  if (store.selectedNodeId) {
    store.updateNodeProperty(store.selectedNodeId, key, value);
  }
}

function handleFireLoadChange(event: Event) {
  const target = event.target as HTMLInputElement;
  handleFieldChange('isFireLoad', target.checked);
}

function handleNodeTypeChange(event: Event) {
  const target = event.target as HTMLSelectElement;
  const newType = target.value as PowerNode['nodeType'];
  if (store.selectedNodeId) {
    store.updateNodeType(store.selectedNodeId, newType);
  }
}

function handlePanelTypeChange(event: Event) {
  const target = event.target as HTMLSelectElement;
  handleFieldChange('panelType', target.value as PanelType);
}

function handleSupplyModeChange(event: Event) {
  const target = event.target as HTMLSelectElement;
  handleFieldChange('supplyMode', target.value as PanelSupplyMode);
}

function handleFixtureCategoryChange(event: Event) {
  const target = event.target as HTMLSelectElement;
  handleFieldChange('category', target.value as FixtureType);
}

function handleManualOverrideChange(event: Event) {
  const target = event.target as HTMLInputElement;
  handleFieldChange('isManualOverride', target.checked);
}

const nodeTypeLabel = computed(() => {
  switch (node.value?.nodeType) {
    case 'transformer':
      return '变压器';
    case 'panel':
      return '配电箱';
    case 'fixture':
      return '用电设备';
    default:
      return '未知';
  }
});

const rating = computed(() => node.value?.rating || null);

function handleRatingChange(field: 'ratedVoltage' | 'ratedCurrent' | 'ratedPower' | 'shortCircuitRating', value: number) {
  if (rating.value) {
    handleFieldChange('rating', { ...rating.value, [field]: value });
  }
}
</script>

<template>
  <div class="h-full flex flex-col bg-white dark:bg-slate-800 border-l border-slate-100 dark:border-slate-700 transition-colors duration-300">
    <div v-if="!node" class="flex-1 flex items-center justify-center text-slate-400">
      <div class="text-center">
        <div class="w-12 h-12 rounded-xl bg-slate-100 dark:bg-slate-700 flex items-center justify-center mx-auto mb-3 transition-colors duration-300">
          <Server class="w-6 h-6" />
        </div>
        <div class="text-sm font-medium text-slate-600 dark:text-slate-300">请选择一个节点</div>
        <div class="text-xs text-slate-400 mt-1">点击左侧树或画布上的节点</div>
      </div>
    </div>

    <template v-else>
      <div class="p-4 border-b border-slate-100 dark:border-slate-700 transition-colors duration-300">
        <div class="flex items-start justify-between mb-3">
          <div class="flex-1">
            <div class="flex items-center gap-2">
              <template v-if="isEditingName">
                <input
                  v-model="editNameValue"
                  class="edit-name-input flex-1 px-2 py-1 border border-blue-300 rounded-md text-sm font-semibold bg-white dark:bg-slate-700 text-slate-800 dark:text-slate-100 focus:outline-none focus:ring-2 focus:ring-blue-500"
                  @keydown.enter="commitEditName"
                  @keydown.escape="cancelEditName"
                  @blur="commitEditName"
                />
              </template>
              <template v-else>
                <h3 class="font-semibold text-slate-800 dark:text-slate-100 text-base flex-1">{{ node.name }}</h3>
                <button
                  v-if="!isShadowMode"
                  class="w-6 h-6 flex items-center justify-center rounded hover:bg-slate-100 dark:hover:bg-slate-700 text-slate-400 hover:text-blue-500 transition-colors"
                  @click="startEditName"
                  title="重命名"
                >
                  <Pencil class="w-3.5 h-3.5" />
                </button>
              </template>
            </div>
            <div class="flex items-center gap-2 mt-1.5">
              <select
                :value="node.nodeType"
                :disabled="isShadowMode || node.nodeType === 'transformer'"
                class="px-2 py-0.5 rounded-md text-xs font-medium bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                @change="handleNodeTypeChange"
              >
                <option v-for="opt in NODE_TYPE_OPTIONS" :key="opt.value" :value="opt.value">
                  {{ opt.label }}
                </option>
              </select>
              <span v-if="node.isFireLoad" class="inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full text-xs font-medium bg-red-50 dark:bg-red-900/30 text-red-500">
                <Link class="w-3.5 h-3.5" />
                消防负荷
              </span>
            </div>
          </div>
          <div class="w-2.5 h-2.5 rounded-full bg-green-500 animate-pulse"></div>
        </div>

        <div v-if="isShadowMode" class="mt-3 p-3 bg-amber-50 dark:bg-amber-900/30 border border-amber-200 dark:border-amber-800 rounded-lg transition-colors duration-300">
          <div class="flex items-start gap-2">
            <AlertTriangle class="w-4 h-4 text-amber-500 flex-shrink-0 mt-0.5" />
            <div>
              <div class="text-xs font-medium text-amber-700 dark:text-amber-400">只读 - 备用路径</div>
              <div class="text-xs text-amber-600 dark:text-amber-500 mt-0.5">此节点为双电源切换箱的备用路径，属性修改需在主供路径节点进行。</div>
            </div>
          </div>
        </div>
      </div>

      <div class="flex-1 min-h-0 overflow-y-auto p-4 space-y-5">
        <!-- 参数设置 -->
        <div>
          <div class="flex items-center gap-2 mb-3">
            <div class="w-1.5 h-4 bg-blue-500 rounded-full"></div>
            <h4 class="text-xs font-semibold text-slate-600 dark:text-slate-400 uppercase tracking-wider">参数设置</h4>
          </div>
          <div class="space-y-3">
            <!-- 标识编码 Mark (all types) -->
            <div>
              <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">标识编码 (Mark)</label>
              <input
                type="text"
                :value="node.mark || ''"
                placeholder="如 T1, AL1"
                :disabled="isShadowMode"
                class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                @input="(e) => handleFieldChange('mark', (e.target as HTMLInputElement).value || null)"
              />
            </div>

            <!-- 设备容量 Pe (all types) -->
            <div>
              <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">设备容量 Pe (kW)</label>
              <input
                type="number"
                :value="node.pe"
                min="0"
                step="0.1"
                :disabled="isShadowMode"
                class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                @input="(e) => handleFieldChange('pe', parseFloat((e.target as HTMLInputElement).value) || 0)"
              />
            </div>

            <!-- 需要系数 Kx (all types) -->
            <div>
              <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">需要系数 Kx</label>
              <input
                type="number"
                :value="node.kx"
                min="0"
                max="1"
                step="0.01"
                :disabled="isShadowMode"
                class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                @input="(e) => handleFieldChange('kx', parseFloat((e.target as HTMLInputElement).value) || 0)"
              />
            </div>

            <!-- 功率因数 Cosφ (all types) -->
            <div>
              <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">功率因数 Cosφ</label>
              <input
                type="number"
                :value="node.cosPhi"
                min="0.1"
                max="1"
                step="0.01"
                :disabled="isShadowMode"
                class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                @input="(e) => handleFieldChange('cosPhi', parseFloat((e.target as HTMLInputElement).value) || 0)"
              />
            </div>

            <!-- 消防负荷 (all types) -->
            <div class="flex items-center justify-between">
              <label class="text-xs font-medium text-slate-500 dark:text-slate-400">消防负荷</label>
              <label class="relative inline-flex items-center cursor-pointer">
                <input
                  type="checkbox"
                  :checked="node.isFireLoad"
                  :disabled="isShadowMode"
                  class="sr-only peer"
                  @change="handleFireLoadChange"
                />
                <div class="w-9 h-5 bg-slate-200 dark:bg-slate-600 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-blue-500 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-4 after:w-4 after:transition-all peer-checked:bg-blue-500 disabled:opacity-50"></div>
              </label>
            </div>

            <!-- Panel-specific fields -->
            <template v-if="node.nodeType === 'panel'">
              <div class="pt-2 border-t border-slate-100 dark:border-slate-700">
                <div class="text-[10px] font-semibold text-slate-400 uppercase tracking-wider mb-2">配电箱属性</div>
              </div>

              <div>
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">配电箱类型</label>
                <select
                  :value="node.panelType"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @change="handlePanelTypeChange"
                >
                  <option v-for="opt in PANEL_TYPE_OPTIONS" :key="opt.value" :value="opt.value">
                    {{ opt.label }}
                  </option>
                </select>
              </div>

              <div>
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">供电方式</label>
                <select
                  :value="node.supplyMode"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @change="handleSupplyModeChange"
                >
                  <option v-for="opt in PANEL_SUPPLY_MODE_OPTIONS" :key="opt.value" :value="opt.value">
                    {{ opt.label }}
                  </option>
                </select>
              </div>

              <div>
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">最大插槽数</label>
                <input
                  type="number"
                  :value="node.maxSlotCount || 24"
                  min="1"
                  step="1"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @input="(e) => handleFieldChange('maxSlotCount', parseInt((e.target as HTMLInputElement).value) || 24)"
                />
              </div>

              <div>
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">重复数量</label>
                <input
                  type="number"
                  :value="node.repeatCount || 1"
                  min="1"
                  step="1"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @input="(e) => handleFieldChange('repeatCount', parseInt((e.target as HTMLInputElement).value) || 1)"
                />
              </div>

              <div class="flex items-center justify-between">
                <label class="text-xs font-medium text-slate-500 dark:text-slate-400">手动覆盖计算结果</label>
                <label class="relative inline-flex items-center cursor-pointer">
                  <input
                    type="checkbox"
                    :checked="node.isManualOverride || false"
                    :disabled="isShadowMode"
                    class="sr-only peer"
                    @change="handleManualOverrideChange"
                  />
                  <div class="w-9 h-5 bg-slate-200 dark:bg-slate-600 peer-focus:outline-none peer-focus:ring-2 peer-focus:ring-blue-500 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-gray-300 after:border after:rounded-full after:h-4 after:w-4 after:transition-all peer-checked:bg-blue-500 disabled:opacity-50"></div>
                </label>
              </div>
            </template>

            <!-- Transformer-specific fields -->
            <template v-if="node.nodeType === 'transformer'">
              <div class="pt-2 border-t border-slate-100 dark:border-slate-700">
                <div class="text-[10px] font-semibold text-slate-400 uppercase tracking-wider mb-2">变压器属性</div>
              </div>

              <div v-if="rating">
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">额定电压 (kV)</label>
                <input
                  type="number"
                  :value="rating.ratedVoltage"
                  min="0"
                  step="0.01"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @input="(e) => handleRatingChange('ratedVoltage', parseFloat((e.target as HTMLInputElement).value) || 0)"
                />
              </div>

              <div v-if="rating">
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">额定电流 (A)</label>
                <input
                  type="number"
                  :value="rating.ratedCurrent"
                  min="0"
                  step="0.1"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @input="(e) => handleRatingChange('ratedCurrent', parseFloat((e.target as HTMLInputElement).value) || 0)"
                />
              </div>

              <div v-if="rating">
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">额定功率 (kVA)</label>
                <input
                  type="number"
                  :value="rating.ratedPower"
                  min="0"
                  step="1"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @input="(e) => handleRatingChange('ratedPower', parseFloat((e.target as HTMLInputElement).value) || 0)"
                />
              </div>

              <div v-if="rating">
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">短路耐受电流 (kA)</label>
                <input
                  type="number"
                  :value="rating.shortCircuitRating"
                  min="0"
                  step="0.1"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @input="(e) => handleRatingChange('shortCircuitRating', parseFloat((e.target as HTMLInputElement).value) || 0)"
                />
              </div>
            </template>

            <!-- Fixture-specific fields -->
            <template v-if="node.nodeType === 'fixture'">
              <div class="pt-2 border-t border-slate-100 dark:border-slate-700">
                <div class="text-[10px] font-semibold text-slate-400 uppercase tracking-wider mb-2">用电设备属性</div>
              </div>

              <div>
                <label class="block text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">设备类型</label>
                <select
                  :value="node.category"
                  :disabled="isShadowMode"
                  class="w-full px-3 py-2 bg-slate-50 dark:bg-slate-700 border border-slate-200 dark:border-slate-600 rounded-lg text-sm text-slate-700 dark:text-slate-200 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent transition-all disabled:opacity-50 disabled:cursor-not-allowed"
                  @change="handleFixtureCategoryChange"
                >
                  <option v-for="opt in FIXTURE_TYPE_OPTIONS" :key="opt.value" :value="opt.value">
                    {{ opt.label }}
                  </option>
                </select>
              </div>
            </template>
          </div>
        </div>

        <!-- 计算结果 -->
        <div>
          <div class="flex items-center gap-2 mb-3">
            <div class="w-1.5 h-4 bg-emerald-500 rounded-full"></div>
            <h4 class="text-xs font-semibold text-slate-600 dark:text-slate-400 uppercase tracking-wider">计算结果</h4>
          </div>
          <div class="grid grid-cols-2 gap-2.5">
            <div class="p-3 rounded-xl bg-gradient-to-br from-blue-50 to-blue-100 dark:from-blue-900/40 dark:to-blue-800/40 border border-blue-100 dark:border-blue-700/50 transition-colors duration-300">
              <div class="text-[10px] font-medium text-blue-500 uppercase tracking-wider mb-1">有功功率</div>
              <div class="flex items-baseline gap-1">
                <span class="text-xl font-bold text-blue-700 dark:text-blue-400">{{ displayValues.pc.toFixed(2) }}</span>
                <span class="text-xs text-blue-600 dark:text-blue-500">kW</span>
              </div>
            </div>

            <div class="p-3 rounded-xl bg-gradient-to-br from-amber-50 to-amber-100 dark:from-amber-900/40 dark:to-amber-800/40 border border-amber-100 dark:border-amber-700/50 transition-colors duration-300">
              <div class="text-[10px] font-medium text-amber-500 uppercase tracking-wider mb-1">无功功率</div>
              <div class="flex items-baseline gap-1">
                <span class="text-xl font-bold text-amber-700 dark:text-amber-400">{{ displayValues.qc.toFixed(2) }}</span>
                <span class="text-xs text-amber-600 dark:text-amber-500">kVar</span>
              </div>
            </div>

            <div class="p-3 rounded-xl bg-gradient-to-br from-purple-50 to-purple-100 dark:from-purple-900/40 dark:to-purple-800/40 border border-purple-100 dark:border-purple-700/50 transition-colors duration-300">
              <div class="text-[10px] font-medium text-purple-500 uppercase tracking-wider mb-1">视在功率</div>
              <div class="flex items-baseline gap-1">
                <span class="text-xl font-bold text-purple-700 dark:text-purple-400">{{ displayValues.sc.toFixed(2) }}</span>
                <span class="text-xs text-purple-600 dark:text-purple-500">kVA</span>
              </div>
            </div>

            <div class="p-3 rounded-xl bg-gradient-to-br from-emerald-50 to-emerald-100 dark:from-emerald-900/40 dark:to-emerald-800/40 border border-emerald-100 dark:border-emerald-700/50 transition-colors duration-300">
              <div class="text-[10px] font-medium text-emerald-500 uppercase tracking-wider mb-1">计算电流</div>
              <div class="flex items-baseline gap-1">
                <span class="text-xl font-bold text-emerald-700 dark:text-emerald-400">{{ displayValues.ic.toFixed(2) }}</span>
                <span class="text-xs text-emerald-600 dark:text-emerald-500">A</span>
              </div>
            </div>
          </div>
        </div>

        <!-- 节点信息 -->
        <div>
          <div class="flex items-center gap-2 mb-3">
            <div class="w-1.5 h-4 bg-slate-400 rounded-full"></div>
            <h4 class="text-xs font-semibold text-slate-600 dark:text-slate-400 uppercase tracking-wider">节点信息</h4>
          </div>
          <div class="bg-slate-50 dark:bg-slate-700 rounded-lg p-3 space-y-2 transition-colors duration-300">
            <div class="flex justify-between items-center">
              <span class="text-xs text-slate-400">节点ID</span>
              <span class="text-xs font-mono text-slate-600 dark:text-slate-300">{{ node.id }}</span>
            </div>
            <div class="flex justify-between items-center">
              <span class="text-xs text-slate-400">节点类型</span>
              <span class="text-xs text-slate-600 dark:text-slate-300">{{ nodeTypeLabel }}</span>
            </div>
            <div class="flex justify-between items-center">
              <span class="text-xs text-slate-400">父节点</span>
              <span class="text-xs text-slate-600 dark:text-slate-300">{{ node.parentId || '无' }}</span>
            </div>
            <div v-if="node.backupParentId" class="flex justify-between items-center">
              <span class="text-xs text-slate-400">备供母线</span>
              <span class="text-xs text-slate-600 dark:text-slate-300">{{ node.backupParentId || '无' }}</span>
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
