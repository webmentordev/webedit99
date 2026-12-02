<template>
    <div class="mx-auto flex max-w-xl flex-col gap-4">
        <div class="flex items-center justify-between">
            <h1 class="text-xl font-semibold text-gray-900">Attach digital file</h1>
            <NuxtLink :to="`/stores/${uuid}/digital-files`"
                class="rounded-lg border border-gray-300 bg-white px-3 py-1.5 text-sm font-medium hover:bg-gray-50">
                Back
            </NuxtLink>
        </div>

        <form class="flex flex-col gap-4" @submit.prevent="submit">
            <div class="rounded-xl border border-gray-300 bg-white p-4 shadow-sm">
                <label for="product" class="mb-1 block text-sm font-medium">Digital product</label>
                <select id="product" v-model="form.product_id" @change="form.product_sub_variant_id = ''"
                    class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400">
                    <option value="" disabled>Select a product</option>
                    <option v-for="p in digitalProducts" :key="p.id" :value="p.id">{{ p.title }}</option>
                </select>
                <p v-if="!loading && digitalProducts.length === 0" class="mt-1 text-xs text-gray-500">
                    No digital products yet. Create a product with "Digital product" ticked first.
                </p>

                <label for="sub_variant" class="mb-1 mt-3 block text-sm font-medium">Sub variant</label>
                <select id="sub_variant" v-model="form.product_sub_variant_id" :disabled="!form.product_id"
                    class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400 disabled:opacity-50">
                    <option value="">All sub variants</option>
                    <option v-for="s in subVariantsFor(form.product_id)" :key="s.id" :value="s.id">
                        {{ s.variant_title }} - {{ s.title }}
                    </option>
                </select>

                <label for="media_file_id" class="mb-1 mt-3 block text-sm font-medium">Media file ID</label>
                <StoreInput id="media_file_id" v-model="form.media_file_id" type="text"
                    placeholder="Paste the media file ID" />

                <div class="mt-3 grid grid-cols-1 gap-3 sm:grid-cols-2">
                    <div>
                        <label for="download_limit" class="mb-1 block text-sm font-medium">Download limit</label>
                        <input id="download_limit" v-model="form.download_limit" type="number" min="1"
                            placeholder="Unlimited"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                    <div>
                        <label for="expires_after_days" class="mb-1 block text-sm font-medium">Expires after
                            (days)</label>
                        <input id="expires_after_days" v-model="form.expires_after_days" type="number" min="1"
                            placeholder="Never"
                            class="w-full rounded-lg border border-gray-300 bg-white px-3 py-2 text-sm focus:outline-none focus:ring-2 focus:ring-gray-400" />
                    </div>
                </div>
            </div>

            <CardsError v-if="error" :text="error" />

            <div class="flex justify-end gap-2">
                <NuxtLink :to="`/stores/${uuid}/digital-files`"
                    class="rounded-lg border border-gray-300 bg-white px-4 py-2 text-sm font-medium hover:bg-gray-50">
                    Cancel
                </NuxtLink>
                <button type="submit" :disabled="saving || !canSubmit"
                    class="rounded-lg bg-gray-900 px-4 py-2 text-sm font-medium text-white hover:bg-gray-800 disabled:opacity-50">
                    {{ saving ? 'Saving...' : 'Attach file' }}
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
    product_id: typeof route.query.product_id === 'string' ? route.query.product_id : '',
    product_sub_variant_id: '',
    media_file_id: '',
    download_limit: '',
    expires_after_days: ''
});

const digitalProducts = ref([]);
const variants = ref([]);
const subVariants = ref([]);
const loading = ref(true);
const saving = ref(false);
const error = ref('');

const canSubmit = computed(() => form.product_id && form.media_file_id.trim());

function toPositiveInt(value) {
    if (value === '' || value === null || value === undefined) return null;
    const n = Number(value);
    return Number.isInteger(n) && n >= 1 ? n : null;
}

function subVariantsFor(productId) {
    if (!productId) return [];
    const variantIds = new Set(variants.value.filter((v) => v.product_id === productId).map((v) => v.id));
    return subVariants.value.filter((s) => variantIds.has(s.product_variant_id));
}

async function fetchOptions() {
    loading.value = true;
    try {
        const [p, v, s] = await Promise.all([
            authFetch(`/system/stores/${uuid.value}/products?per_page=100`, { method: 'GET' }),
            authFetch(`/system/stores/${uuid.value}/product-variants?per_page=100`, { method: 'GET' }),
            authFetch(`/system/stores/${uuid.value}/product-sub-variants?per_page=100`, { method: 'GET' })
        ]);
        digitalProducts.value = (p?.data || []).filter((x) => x.is_digital);
        variants.value = v?.data || [];
        subVariants.value = s?.data || [];
    } catch (e) {
        error.value = e.statusMessage || 'Failed to load options.';
    } finally {
        loading.value = false;
    }
}

async function submit() {
    if (!canSubmit.value) return;

    saving.value = true;
    error.value = '';
    try {
        await authFetch(`/system/stores/${uuid.value}/digital-files`, {
            method: 'POST',
            body: {
                product_id: form.product_id,
                product_sub_variant_id: form.product_sub_variant_id || null,
                media_file_id: form.media_file_id.trim(),
                download_limit: toPositiveInt(form.download_limit),
                expires_after_days: toPositiveInt(form.expires_after_days)
            }
        });

        await navigateTo(`/stores/${uuid.value}/digital-files`);
    } catch (e) {
        error.value = e.statusMessage || 'Failed to attach digital file.';
    } finally {
        saving.value = false;
    }
}

onMounted(fetchOptions);

useHead({
    title: 'Attach digital file - webedit99'
});
</script>