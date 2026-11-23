<template>
    <div class="flex flex-col gap-4">
        <h1 class="text-xl font-semibold text-gray-900">Coupon usages</h1>

        <div class="flex flex-wrap items-center gap-2">
            <select v-model="couponId"
                class="rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400">
                <option value="">All coupons</option>
                <option v-for="c in coupons" :key="c.id" :value="c.id">{{ c.code }}</option>
            </select>
            <select v-model="customerId"
                class="rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400">
                <option value="">All customers</option>
                <option v-for="c in customers" :key="c.id" :value="c.id">{{ c.name }} ({{ c.email }})</option>
            </select>
        </div>

        <div v-if="error">
            <CardsError :text="error" />
            <button type="button" @click="fetchItems"
                class="mt-3 rounded-lg border border-gray-300 bg-white px-3 py-1.5 text-sm font-medium hover:bg-gray-50">
                Try again
            </button>
        </div>

        <div class="overflow-x-auto rounded-xl border border-gray-300 bg-white shadow-sm">
            <table class="w-full text-left text-sm">
                <thead class="border-b border-gray-300 bg-gray-100 text-xs uppercase tracking-wide text-gray-500">
                    <tr>
                        <th class="px-4 py-2 font-semibold">Coupon</th>
                        <th class="px-4 py-2 font-semibold">Customer</th>
                        <th class="px-4 py-2 font-semibold">Order</th>
                        <th class="px-4 py-2 font-semibold">Used</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-if="loading">
                        <td colspan="4" class="px-4 py-10 text-center text-gray-500">Loading usages...</td>
                    </tr>
                    <tr v-else-if="items.length === 0">
                        <td colspan="4" class="px-4 py-10 text-center text-gray-500">No usages found.</td>
                    </tr>
                    <template v-else>
                        <tr v-for="u in items" :key="u.id"
                            class="border-b border-gray-200 last:border-0 hover:bg-gray-50">
                            <td class="px-4 py-2 font-medium text-gray-900">{{ u.coupon_code }}</td>
                            <td class="px-4 py-2 text-gray-600">
                                {{ u.customer_name }}
                                <p class="text-xs text-gray-500">{{ u.customer_email }}</p>
                            </td>
                            <td class="px-4 py-2 text-xs text-gray-600">{{ u.order_id }}</td>
                            <td class="px-4 py-2 text-gray-600">{{ formatDate(u.created_at) }}</td>
                        </tr>
                    </template>
                </tbody>
            </table>
        </div>

        <div class="flex items-center justify-between text-sm text-gray-600">
            <span>{{ total }} usage{{ total === 1 ? '' : 's' }}</span>
            <div class="flex items-center gap-2">
                <button type="button" :disabled="page <= 1" @click="page--"
                    class="rounded-lg border border-gray-300 bg-white px-3 py-1.5 hover:bg-gray-50 disabled:opacity-50">
                    Previous
                </button>
                <span>Page {{ page }} of {{ totalPages }}</span>
                <button type="button" :disabled="page >= totalPages" @click="page++"
                    class="rounded-lg border border-gray-300 bg-white px-3 py-1.5 hover:bg-gray-50 disabled:opacity-50">
                    Next
                </button>
            </div>
        </div>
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

const items = ref([]);
const coupons = ref([]);
const customers = ref([]);
const total = ref(0);
const loading = ref(true);
const error = ref('');

const page = ref(1);
const perPage = 20;
const couponId = ref('');
const customerId = ref('');

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / perPage)));

async function fetchOptions() {
    try {
        const [c, u] = await Promise.all([
            authFetch(`/system/stores/${uuid.value}/coupons?per_page=100`, { method: 'GET' }),
            authFetch(`/system/stores/${uuid.value}/customers?per_page=100`, { method: 'GET' })
        ]);
        coupons.value = c?.data || [];
        customers.value = u?.data || [];
    } catch (e) {
        coupons.value = [];
        customers.value = [];
    }
}

async function fetchItems() {
    loading.value = true;
    error.value = '';
    try {
        const params = new URLSearchParams({
            page: String(page.value),
            per_page: String(perPage)
        });
        if (couponId.value) params.set('coupon_id', couponId.value);
        if (customerId.value) params.set('customer_id', customerId.value);

        const data = await authFetch(`/system/stores/${uuid.value}/coupon-usages?${params}`, {
            method: 'GET'
        });

        items.value = data?.data || [];
        total.value = data?.total || 0;
    } catch (e) {
        error.value = e.statusMessage || 'Failed to load usages.';
    } finally {
        loading.value = false;
    }
}

function formatDate(value) {
    return new Date(value).toLocaleString();
}

watch([couponId, customerId], () => {
    if (page.value === 1) fetchItems();
    else page.value = 1;
});

watch(page, fetchItems);

onMounted(() => {
    fetchOptions();
    fetchItems();
});

useHead({
    title: 'Coupon usages - webedit99'
});
</script>