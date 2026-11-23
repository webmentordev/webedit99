<template>
    <div class="flex flex-col gap-4">
        <div class="flex items-center justify-between">
            <h1 class="text-xl font-semibold text-gray-900">Coupons</h1>
            <NuxtLink :to="`/stores/${uuid}/coupons/create`"
                class="rounded-lg bg-gray-900 px-4 py-2 text-sm font-medium text-white hover:bg-gray-800">
                Create coupon
            </NuxtLink>
        </div>

        <div class="flex flex-wrap items-center gap-2">
            <div class="w-64">
                <StoreInput id="search" v-model="search" type="text" placeholder="Search code" />
            </div>
            <select v-model="status"
                class="rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400">
                <option value="">All statuses</option>
                <option value="true">Active</option>
                <option value="false">Inactive</option>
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
                        <th class="px-4 py-2 font-semibold">Code</th>
                        <th class="px-4 py-2 font-semibold">Discount</th>
                        <th class="px-4 py-2 font-semibold">Customer</th>
                        <th class="px-4 py-2 font-semibold">Uses</th>
                        <th class="px-4 py-2 font-semibold">Valid</th>
                        <th class="px-4 py-2 font-semibold">Status</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-if="loading">
                        <td colspan="6" class="px-4 py-10 text-center text-gray-500">Loading coupons...</td>
                    </tr>
                    <tr v-else-if="items.length === 0">
                        <td colspan="6" class="px-4 py-10 text-center text-gray-500">No coupons found.</td>
                    </tr>
                    <template v-else>
                        <tr v-for="c in items" :key="c.id"
                            class="border-b border-gray-200 last:border-0 hover:bg-gray-50">
                            <td class="px-4 py-2 font-medium text-gray-900">
                                {{ c.code }}
                                <span v-if="c.is_featured"
                                    class="ml-2 rounded-full bg-yellow-100 px-2 py-0.5 text-xs font-medium text-yellow-800">
                                    Featured
                                </span>
                            </td>
                            <td class="px-4 py-2 text-gray-600">
                                {{ c.off_percent }}%
                                <p v-if="c.max_discount_amount !== null" class="text-xs text-gray-500">
                                    max {{ c.max_discount_amount }}
                                </p>
                                <p v-if="c.min_order_amount !== null" class="text-xs text-gray-500">
                                    min order {{ c.min_order_amount }}
                                </p>
                            </td>
                            <td class="px-4 py-2 text-gray-600">{{ c.customer_name || 'Everyone' }}</td>
                            <td class="px-4 py-2 text-gray-600">
                                {{ c.total_uses }} / {{ c.max_total_uses ?? 'unlimited' }}
                                <p class="text-xs text-gray-500">{{ c.max_uses_per_customer }} per customer</p>
                            </td>
                            <td class="px-4 py-2 text-gray-600">
                                <p>{{ c.starts_at ? formatDate(c.starts_at) : 'Now' }}</p>
                                <p class="text-xs text-gray-500">
                                    until {{ c.expires_at ? formatDate(c.expires_at) : 'no expiry' }}
                                </p>
                            </td>
                            <td class="px-4 py-2">
                                <span class="rounded-full px-2 py-0.5 text-xs font-medium" :class="statusOf(c).class">
                                    {{ statusOf(c).label }}
                                </span>
                            </td>
                        </tr>
                    </template>
                </tbody>
            </table>
        </div>

        <div class="flex items-center justify-between text-sm text-gray-600">
            <span>{{ total }} coupon{{ total === 1 ? '' : 's' }}</span>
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
const total = ref(0);
const loading = ref(true);
const error = ref('');

const page = ref(1);
const perPage = 20;
const search = ref('');
const status = ref('');

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / perPage)));

function statusOf(c) {
    const now = Date.now();
    if (!c.is_active) return { label: 'Inactive', class: 'bg-red-100 text-red-700' };
    if (c.expires_at && new Date(c.expires_at).getTime() < now)
        return { label: 'Expired', class: 'bg-gray-200 text-gray-700' };
    if (c.starts_at && new Date(c.starts_at).getTime() > now)
        return { label: 'Scheduled', class: 'bg-blue-100 text-blue-700' };
    if (c.max_total_uses !== null && c.total_uses >= c.max_total_uses)
        return { label: 'Used up', class: 'bg-gray-200 text-gray-700' };
    return { label: 'Active', class: 'bg-green-100 text-green-700' };
}

async function fetchItems() {
    loading.value = true;
    error.value = '';
    try {
        const params = new URLSearchParams({
            page: String(page.value),
            per_page: String(perPage)
        });
        if (search.value.trim()) params.set('search', search.value.trim());
        if (status.value) params.set('is_active', status.value);

        const data = await authFetch(`/system/stores/${uuid.value}/coupons?${params}`, {
            method: 'GET'
        });

        items.value = data?.data || [];
        total.value = data?.total || 0;
    } catch (e) {
        error.value = e.statusMessage || 'Failed to load coupons.';
    } finally {
        loading.value = false;
    }
}

function formatDate(value) {
    return new Date(value).toLocaleDateString();
}

let timer;
watch(search, () => {
    clearTimeout(timer);
    timer = setTimeout(() => {
        if (page.value === 1) fetchItems();
        else page.value = 1;
    }, 300);
});

watch(status, () => {
    if (page.value === 1) fetchItems();
    else page.value = 1;
});

watch(page, fetchItems);

onMounted(fetchItems);
onBeforeUnmount(() => clearTimeout(timer));

useHead({
    title: 'Coupons - webedit99'
});
</script>