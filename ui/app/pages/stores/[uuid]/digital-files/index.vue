<template>
    <div class="flex flex-col gap-4">
        <div class="flex items-center justify-between">
            <h1 class="text-xl font-semibold text-gray-900">Digital files</h1>
            <NuxtLink :to="`/stores/${uuid}/digital-files/create`"
                class="rounded-lg bg-gray-900 px-4 py-2 text-sm font-medium text-white hover:bg-gray-800">
                Attach digital file
            </NuxtLink>
        </div>

        <div class="flex flex-wrap items-center gap-2">
            <select v-model="productId"
                class="rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400">
                <option value="">All products</option>
                <option v-for="p in products" :key="p.id" :value="p.id">{{ p.title }}</option>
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
                        <th class="px-4 py-2 font-semibold">Product</th>
                        <th class="px-4 py-2 font-semibold">Sub variant</th>
                        <th class="px-4 py-2 font-semibold">Media file</th>
                        <th class="px-4 py-2 font-semibold">Download limit</th>
                        <th class="px-4 py-2 font-semibold">Expires after</th>
                        <th class="px-4 py-2 font-semibold">Created</th>
                    </tr>
                </thead>
                <tbody>
                    <tr v-if="loading">
                        <td colspan="6" class="px-4 py-10 text-center text-gray-500">Loading digital files...</td>
                    </tr>
                    <tr v-else-if="items.length === 0">
                        <td colspan="6" class="px-4 py-10 text-center text-gray-500">No digital files found.</td>
                    </tr>
                    <template v-else>
                        <tr v-for="d in items" :key="d.id"
                            class="border-b border-gray-200 last:border-0 hover:bg-gray-50">
                            <td class="px-4 py-2 font-medium text-gray-900">{{ d.product_title }}</td>
                            <td class="px-4 py-2 text-gray-600">{{ d.sub_variant_title || 'All' }}</td>
                            <td class="px-4 py-2 text-xs text-gray-600">{{ d.media_file_id }}</td>
                            <td class="px-4 py-2 text-gray-600">{{ d.download_limit ?? 'Unlimited' }}</td>
                            <td class="px-4 py-2 text-gray-600">
                                {{ d.expires_after_days ? `${d.expires_after_days} days` : 'Never' }}
                            </td>
                            <td class="px-4 py-2 text-gray-600">{{ formatDate(d.created_at) }}</td>
                        </tr>
                    </template>
                </tbody>
            </table>
        </div>

        <div class="flex items-center justify-between text-sm text-gray-600">
            <span>{{ total }} file{{ total === 1 ? '' : 's' }}</span>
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
const products = ref([]);
const total = ref(0);
const loading = ref(true);
const error = ref('');

const page = ref(1);
const perPage = 20;
const productId = ref('');

const totalPages = computed(() => Math.max(1, Math.ceil(total.value / perPage)));

async function fetchProducts() {
    try {
        const data = await authFetch(`/system/stores/${uuid.value}/products?per_page=100`, {
            method: 'GET'
        });
        products.value = data?.data || [];
    } catch (e) {
        products.value = [];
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
        if (productId.value) params.set('product_id', productId.value);

        const data = await authFetch(`/system/stores/${uuid.value}/digital-files?${params}`, {
            method: 'GET'
        });

        items.value = data?.data || [];
        total.value = data?.total || 0;
    } catch (e) {
        error.value = e.statusMessage || 'Failed to load digital files.';
    } finally {
        loading.value = false;
    }
}

function formatDate(value) {
    return new Date(value).toLocaleDateString();
}

watch(productId, () => {
    if (page.value === 1) fetchItems();
    else page.value = 1;
});

watch(page, fetchItems);

onMounted(() => {
    fetchProducts();
    fetchItems();
});

useHead({
    title: 'Digital files - webedit99'
});
</script>