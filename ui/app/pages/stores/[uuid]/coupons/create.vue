<template>
    <div class="mx-auto flex max-w-xl flex-col gap-4">
        <div class="flex items-center justify-between">
            <h1 class="text-xl font-semibold text-gray-900">Create coupon</h1>
            <NuxtLink :to="`/stores/${uuid}/coupons`"
                class="rounded-lg border border-gray-300 bg-white px-3 py-1.5 text-sm font-medium hover:bg-gray-50">
                Back
            </NuxtLink>
        </div>

        <form class="flex flex-col gap-4" @submit.prevent="submit">
            <div class="rounded-xl border border-gray-300 bg-white p-4 shadow-sm">
                <label for="code" class="mb-1 block text-sm font-medium">Code</label>
                <StoreInput id="code" v-model="form.code" type="text" placeholder="e.g. SUMMER20" />

                <label for="off_percent" class="mb-1 mt-3 block text-sm font-medium">Discount percent</label>
                <input id="off_percent" v-model="form.off_percent" type="number" min="0.01" max="100" step="0.01"
                    class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />

                <label for="customer" class="mb-1 mt-3 block text-sm font-medium">Restrict to customer</label>
                <select id="customer" v-model="form.customer_id"
                    class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400">
                    <option value="">Everyone</option>
                    <option v-for="c in customers" :key="c.id" :value="c.id">{{ c.name }} ({{ c.email }})</option>
                </select>
            </div>

            <div class="rounded-xl border border-gray-300 bg-white p-4 shadow-sm">
                <h2 class="mb-3 text-sm font-semibold text-gray-900">Limits</h2>

                <div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
                    <div>
                        <label for="max_total_uses" class="mb-1 block text-sm font-medium">Max total uses</label>
                        <input id="max_total_uses" v-model="form.max_total_uses" type="number" min="1"
                            placeholder="Unlimited"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                    <div>
                        <label for="max_uses_per_customer" class="mb-1 block text-sm font-medium">Uses per
                            customer</label>
                        <input id="max_uses_per_customer" v-model="form.max_uses_per_customer" type="number" min="1"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                    <div>
                        <label for="min_order_amount" class="mb-1 block text-sm font-medium">Min order amount</label>
                        <input id="min_order_amount" v-model="form.min_order_amount" type="number" min="0"
                            placeholder="None"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                    <div>
                        <label for="max_discount_amount" class="mb-1 block text-sm font-medium">Max discount
                            amount</label>
                        <input id="max_discount_amount" v-model="form.max_discount_amount" type="number" min="0"
                            placeholder="None"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                    <div>
                        <label for="starts_at" class="mb-1 block text-sm font-medium">Starts at</label>
                        <input id="starts_at" v-model="form.starts_at" type="datetime-local"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                    <div>
                        <label for="expires_at" class="mb-1 block text-sm font-medium">Expires at</label>
                        <input id="expires_at" v-model="form.expires_at" type="datetime-local"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                </div>

                <div class="mt-4 flex flex-col gap-2 text-sm">
                    <label class="flex items-center gap-2">
                        <input v-model="form.is_active" type="checkbox" class="h-4 w-4" />
                        Active
                    </label>
                    <label class="flex items-center gap-2">
                        <input v-model="form.is_featured" type="checkbox" class="h-4 w-4" />
                        Featured
                    </label>
                </div>
            </div>

            <CardsError v-if="error" :text="error" />

            <div class="flex justify-end gap-2">
                <NuxtLink :to="`/stores/${uuid}/coupons`"
                    class="rounded-lg border border-gray-300 bg-white px-4 py-2 text-sm font-medium hover:bg-gray-50">
                    Cancel
                </NuxtLink>
                <button type="submit" :disabled="saving || !canSubmit"
                    class="rounded-lg bg-gray-900 px-4 py-2 text-sm font-medium text-white hover:bg-gray-800 disabled:opacity-50">
                    {{ saving ? 'Creating...' : 'Create coupon' }}
                </button>
            </div>
        </form>
    </div>
</template>

<script setup>
definePageMeta({
    middleware: 'auth',
    layout: 'store'
});

const route = useRoute();
const { authFetch } = useAuthFetch();

const uuid = computed(() => route.params.uuid);

const form = reactive({
    code: '',
    off_percent: '',
    customer_id: '',
    max_total_uses: '',
    max_uses_per_customer: 1,
    min_order_amount: '',
    max_discount_amount: '',
    starts_at: '',
    expires_at: '',
    is_active: true,
    is_featured: false
});

const customers = ref([]);
const saving = ref(false);
const error = ref('');

const percent = computed(() => {
    const n = Number(form.off_percent);
    return form.off_percent !== '' && Number.isFinite(n) && n > 0 && n <= 100 ? n : null;
});

const canSubmit = computed(() => form.code.trim() && percent.value !== null);

function toInt(value) {
    if (value === '' || value === null || value === undefined) return null;
    const n = Number(value);
    return Number.isInteger(n) && n >= 0 ? n : null;
}

function toIso(value) {
    return value ? new Date(value).toISOString() : null;
}

async function fetchCustomers() {
    try {
        const data = await authFetch(`/system/stores/${uuid.value}/customers?per_page=100`, {
            method: 'GET'
        });
        customers.value = data?.data || [];
    } catch (e) {
        customers.value = [];
    }
}

async function submit() {
    if (!canSubmit.value) return;

    saving.value = true;
    error.value = '';
    try {
        await authFetch(`/system/stores/${uuid.value}/coupons`, {
            method: 'POST',
            body: {
                code: form.code.trim(),
                off_percent: percent.value,
                customer_id: form.customer_id || null,
                max_total_uses: toInt(form.max_total_uses),
                max_uses_per_customer: toInt(form.max_uses_per_customer) || 1,
                min_order_amount: toInt(form.min_order_amount),
                max_discount_amount: toInt(form.max_discount_amount),
                starts_at: toIso(form.starts_at),
                expires_at: toIso(form.expires_at),
                is_active: form.is_active,
                is_featured: form.is_featured
            }
        });

        await navigateTo(`/stores/${uuid.value}/coupons`);
    } catch (e) {
        error.value = e.statusMessage || 'Failed to create coupon.';
    } finally {
        saving.value = false;
    }
}

onMounted(fetchCustomers);

useHead({
    title: 'Create coupon - webedit99'
});
</script>