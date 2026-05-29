// AbutionGraph 配置中心 - JavaScript 应用逻辑

// ========================================
// 全局状态
// ========================================
const state = {
    schema: {
        classes: {},
        relations: {},
        functions: {},
        axioms: [],
        permissions: []
    },
    graph: {
        vertices: [],
        edges: []
    },
    sandboxes: [],
    causalEvents: [],
    olapCubes: [],
    executionHistory: [],
    selectedFunction: null,
    selectedSandbox: null
};

// ========================================
// 初始化
// ========================================
document.addEventListener('DOMContentLoaded', () => {
    initNavigation();
    initSchemaTabs();
    initArchitectureDiagram();
    updateStatusTime();
    setInterval(updateStatusTime, 1000);
    loadTelecomSchema();
    generateCausalEvents();
});

// ========================================
// 导航
// ========================================
function initNavigation() {
    const navItems = document.querySelectorAll('.nav-item');
    const views = document.querySelectorAll('.view');

    navItems.forEach(item => {
        item.addEventListener('click', () => {
            const viewId = item.dataset.view;

            navItems.forEach(n => n.classList.remove('active'));
            item.classList.add('active');

            views.forEach(v => v.classList.remove('active'));
            document.getElementById(`view-${viewId}`).classList.add('active');

            // 切换视图时刷新图表
            if (viewId === 'graph') {
                setTimeout(renderGraphVisualization, 100);
            } else if (viewId === 'causal') {
                setTimeout(renderCausalChain, 100);
            }
        });
    });
}

// ========================================
// Schema Tabs
// ========================================
function initSchemaTabs() {
    const tabBtns = document.querySelectorAll('.tab-btn');
    const tabContents = document.querySelectorAll('.tab-content');

    tabBtns.forEach(btn => {
        btn.addEventListener('click', () => {
            const tabId = btn.dataset.tab;

            tabBtns.forEach(b => b.classList.remove('active'));
            btn.classList.add('active');

            tabContents.forEach(c => c.classList.remove('active'));
            document.getElementById(`tab-${tabId}`).classList.add('active');
        });
    });
}

// ========================================
// 架构图交互
// ========================================
function initArchitectureDiagram() {
    const components = document.querySelectorAll('.component');

    components.forEach(comp => {
        comp.addEventListener('click', () => {
            const componentId = comp.dataset.component;
            showComponentDetail(componentId);
        });
    });
}

const componentDetails = {
    'graph-search': {
        title: '图语义检索',
        description: '融合向量语义与图结构查询能力，实现混合检索。',
        capabilities: ['向量最近邻检索 (HNSW)', '图结构关联查询', '语义+结构联合排序', '多跳路径查询'],
        spec: '召回率: 95%+\n查询延迟: <50ms\n支持维度: 1536'
    },
    'temporal-agg': {
        title: '时序聚合',
        description: '原生时间窗口聚合引擎，零 ETL 实时计算。',
        capabilities: ['滑动时间窗口', '多粒度聚合 (分钟/小时/日/月/年)', '多属性分组 OLAP', '状态演变追踪'],
        spec: '聚合延迟: <1s\n窗口数量: 10万+\n支持维度: 无限制'
    },
    'olap': {
        title: 'OLAP 多维分析',
        description: '数据立方体支持钻取/上卷/切片/切块操作。',
        capabilities: ['数据立方体构建', 'Drill Down (钻取)', 'Roll Up (上卷)', 'Slice (切片) / Dice (切块)'],
        spec: '查询延迟: <2s\n支持维度: 20+\n度量类型: SUM/AVG/COUNT...'
    },
    'ai-fusion': {
        title: 'AI 融合',
        description: 'LLM 与数据的原生闭环，支撑 Agent 自主运行。',
        capabilities: ['Schema 内嵌 LLM 调用', '自然语言查询', '决策推理', '可解释生成'],
        spec: '模型支持: GPT-4 / Claude / 本地\nToken 优化: RAG 检索'
    },
    'action-func': {
        title: '行动函数',
        description: '状态变更触发函数执行，数据拥有主动行为能力。',
        capabilities: ['条件触发机制', 'Builtin 内置函数', 'LLM 决策函数', '因果传导链'],
        spec: '触发延迟: <100ms\n支持并发: 10000+\n传导深度: 无限制'
    },
    'causal': {
        title: '因果推理',
        description: '自动追踪因果链，支持 LLM 自然语言解释。',
        capabilities: ['前向因果传播', '后向根因追溯', 'LLM 解释生成', '因果可视化'],
        spec: '追踪深度: 10+\n解释生成: <3s\n可视化: 实时'
    },
    'schema': {
        title: '本体模型',
        description: 'Schema 定义世界模型完整规则，一次定义生成所有产物。',
        capabilities: ['概念/关系/函数/公理/实例', '继承与多态', '自动代码生成', '版本管理'],
        spec: '编译时间: <1s\n生成产物: DDL/API/TS类型/权限'
    },
    'global-st-index': {
        title: '全局时空索引',
        description: '跨存储引擎的统一时空查询能力。',
        capabilities: ['全局时空索引', 'H3 地理网格', '时间分区', '跨引擎查询'],
        spec: '查询延迟: <10ms\n索引规模: 1000亿+\n一致性: 线性一致'
    },
    'global-tx': {
        title: '全局唯一事务',
        description: '2PC 协议保证跨图/向量/时序/文档的 ACID。',
        capabilities: ['两阶段提交 (2PC)', '死锁检测', '事务回滚', 'WAL 日志'],
        spec: '提交延迟: <50ms\n回滚延迟: <30ms\n跨引擎数: 4+'
    },
    'global-sched': {
        title: '全局资源调度',
        description: '计算与存储资源的智能协调分配。',
        capabilities: ['计算资源池', '负载均衡', '存储均衡', '弹性扩缩容'],
        spec: '调度延迟: <5ms\n利用率: 80%+\n扩缩容: 秒级'
    },
    'doc-store': {
        title: '文档存储',
        description: 'JSON/全文存储，MongoDB 兼容接口。',
        capabilities: ['文档 CRUD', '全文索引', '倒排索引', '向量+文档联合'],
        spec: '存储格式: JSON/BSON\n全文索引: Lucene\n查询延迟: <20ms'
    },
    'etl': {
        title: 'ETL 管道',
        description: '数据抽取、转换、加载，零依赖直入本体。',
        capabilities: ['多数据源支持', '流批一体', 'Schema 映射', '错误处理'],
        spec: '吞吐量: 10万/s\n延迟: <100ms\n源支持: 20+'
    },
    'vectorizer': {
        title: '向量化',
        description: '嵌入模型集成，自动生成向量表示。',
        capabilities: ['多模型支持', '批量向量化', '向量缓存', '增量更新'],
        spec: '模型: OpenAI/Custom\n批处理: 1000/批\n维度: 768/1536/3072'
    },
    'rule-engine': {
        title: '规则引擎',
        description: '业务规则与约束校验，保障世界运行逻辑合法。',
        capabilities: ['Invariant 约束', 'Precondition 检查', 'Postcondition 校验', '规则冲突检测'],
        spec: '规则数量: 无限制\n冲突检测: 自动\n性能: 微秒级'
    }
};

function showComponentDetail(componentId) {
    const detail = componentDetails[componentId];
    if (!detail) return;

    const panel = document.getElementById('arch-detail');
    const title = document.getElementById('detail-title');
    const content = document.getElementById('detail-content');

    title.textContent = detail.title;
    content.innerHTML = `
        <div class="detail-section">
            <p>${detail.description}</p>
        </div>
        <div class="detail-section">
            <h4>核心能力</h4>
            <ul style="list-style: none; padding: 0;">
                ${detail.capabilities.map(c => `<li style="padding: 8px 0; border-bottom: 1px solid var(--border);">✓ ${c}</li>`).join('')}
            </ul>
        </div>
        <div class="detail-section">
            <h4>技术规格</h4>
            <div class="code-block">${detail.spec.split('\n').join('\n')}</div>
        </div>
    `;

    panel.classList.add('open');
}

function closeDetail() {
    document.getElementById('arch-detail').classList.remove('open');
}

// ========================================
// Schema 配置
// ========================================
function loadTelecomSchema() {
    state.schema = {
        classes: {
            'telecom.customer': {
                name: '客户',
                attributes: [
                    { name: 'name', type: 'String', required: true },
                    { name: 'phone_number', type: 'String', required: true },
                    { name: 'credit_score', type: 'Integer', default: 700 },
                    { name: 'balance', type: 'Float', default: 0.0 },
                    { name: 'risk_score', type: 'Float', default: 0.0 }
                ],
                temporal: false
            },
            'telecom.account': {
                name: '账户',
                attributes: [
                    { name: 'account_number', type: 'String', required: true },
                    { name: 'account_type', type: 'Enum', values: ['prepaid', 'postpaid'] },
                    { name: 'status', type: 'Enum', values: ['active', 'suspended', 'closed'] }
                ],
                temporal: false
            },
            'telecom.device': {
                name: '设备',
                attributes: [
                    { name: 'imei', type: 'String', required: true },
                    { name: 'device_type', type: 'Enum', values: ['smartphone', 'tablet', 'iot'] }
                ],
                temporal: true
            },
            'telecom.plan': {
                name: '套餐',
                attributes: [
                    { name: 'plan_name', type: 'String', required: true },
                    { name: 'monthly_fee', type: 'Float', required: true },
                    { name: 'data_quota_mb', type: 'Integer', default: 1024 }
                ],
                temporal: false
            },
            'telecom.call_record': {
                name: '通话记录',
                attributes: [
                    { name: 'caller_number', type: 'String', required: true },
                    { name: 'callee_number', type: 'String', required: true },
                    { name: 'duration_seconds', type: 'Integer', default: 0 },
                    { name: 'call_type', type: 'Enum', values: ['voice', 'video', 'voicemail'] }
                ],
                temporal: true
            },
            'telecom.data_usage': {
                name: '流量使用',
                attributes: [
                    { name: 'phone_number', type: 'String', required: true },
                    { name: 'bytes_used', type: 'Integer', default: 0 },
                    { name: 'apn', type: 'String' }
                ],
                temporal: true
            },
            'telecom.order': {
                name: '订单',
                attributes: [
                    { name: 'order_type', type: 'Enum', values: ['new_subscription', 'plan_change', 'device_purchase', 'recharge'] },
                    { name: 'amount', type: 'Float', default: 0.0 },
                    { name: 'status', type: 'Enum', values: ['pending', 'approved', 'rejected', 'completed'] }
                ],
                temporal: true
            },
            'telecom.cell_tower': {
                name: '基站',
                attributes: [
                    { name: 'tower_id', type: 'String', required: true },
                    { name: 'latitude', type: 'Float', required: true },
                    { name: 'longitude', type: 'Float', required: true },
                    { name: 'capacity', type: 'Integer', default: 1000 }
                ],
                temporal: true
            }
        },
        relations: {
            'telecom.owns_account': { name: '拥有账户', source: 'telecom.customer', target: 'telecom.account' },
            'telecom.uses_device': { name: '使用设备', source: 'telecom.customer', target: 'telecom.device' },
            'telecom.subscribes_plan': { name: '订阅套餐', source: 'telecom.account', target: 'telecom.plan' },
            'telecom.makes_call': { name: '发起通话', source: 'telecom.customer', target: 'telecom.call_record' },
            'telecom.uses_data': { name: '使用流量', source: 'telecom.customer', target: 'telecom.data_usage' },
            'telecom.places_order': { name: '下单', source: 'telecom.customer', target: 'telecom.order' },
            'telecom.connects_to_tower': { name: '连接基站', source: 'telecom.device', target: 'telecom.cell_tower' }
        },
        functions: {
            'telecom.check_balance': {
                name: '余额检查',
                description: '检查账户余额是否充足',
                type: 'builtin',
                uses_llm: false,
                input_attrs: ['balance', 'threshold']
            },
            'telecom.calculate_charges': {
                name: '费用计算',
                description: '计算使用费用 (时长 * 0.01 + 流量MB * 0.001)',
                type: 'builtin',
                uses_llm: false,
                input_attrs: ['duration', 'data_mb']
            },
            'telecom.risk_score': {
                name: '风险评分',
                description: '计算欺诈风险评分',
                type: 'builtin',
                uses_llm: false,
                input_attrs: ['late_payments', 'debt_ratio']
            },
            'telecom.approve_order': {
                name: '订单审批',
                description: '根据信用评分审批订单 (LLM 决策)',
                type: 'llm_decision',
                uses_llm: true,
                input_attrs: ['credit_score', 'amount'],
                conditions: [{ attr: 'order_type', op: 'IN', value: ['new_subscription', 'plan_change'] }]
            },
            'telecom.risk_alert': {
                name: '风险告警',
                description: '风险评分超过 70 时触发告警',
                type: 'builtin',
                uses_llm: false,
                input_attrs: ['risk_score'],
                conditions: [{ attr: 'risk_score', op: 'GT', value: 70 }]
            }
        },
        axioms: [],
        permissions: [
            { target: 'telecom.customer', principals: [{ role: 'customer' }], effect: 'allow', attributes: ['name', 'phone_number', 'balance'] },
            { target: 'telecom.customer', principals: [{ role: 'admin' }], effect: 'allow', attributes: ['*'] }
        ]
    };

    renderClasses();
    renderFunctions();
    renderPermissions();
    updateSchemaJson();
    renderRelationsDiagram();
    generateGraphData();
    showToast('已加载运营商本体 Schema', 'success');
}

function renderClasses() {
    const container = document.getElementById('classes-list');
    container.innerHTML = '';

    Object.entries(state.schema.classes).forEach(([id, cls]) => {
        const card = document.createElement('div');
        card.className = 'class-card';
        card.innerHTML = `
            <div class="class-name">${cls.name} <span style="color: var(--text-muted); font-size: 12px;">(${id})</span></div>
            <div class="class-props">
                ${cls.attributes.map(a => `${a.name}: ${a.type}${a.required ? ' *' : ''}`).join(', ')}
            </div>
            ${cls.temporal ? '<span style="color: var(--warning); font-size: 11px;">⏱️ 时序</span>' : ''}
        `;
        card.onclick = () => editClass(id);
        container.appendChild(card);
    });
}

function renderFunctions() {
    const container = document.getElementById('function-list');
    if (!container) return;
    container.innerHTML = '';

    Object.entries(state.schema.functions).forEach(([id, func]) => {
        const item = document.createElement('div');
        item.className = 'function-item';
        item.innerHTML = `
            <div style="font-weight: 600;">${func.name}</div>
            <div style="font-size: 12px; color: var(--text-secondary);">${func.description}</div>
            ${func.uses_llm ? '<span style="color: var(--primary); font-size: 11px;">🤖 LLM</span>' : '<span style="color: var(--text-muted); font-size: 11px;">⚙️ Builtin</span>'}
        `;
        item.onclick = () => selectFunction(id);
        container.appendChild(item);
    });
}

function renderPermissions() {
    const container = document.getElementById('permissions-list');
    if (!container) return;
    container.innerHTML = '';

    state.schema.permissions.forEach(perm => {
        const card = document.createElement('div');
        card.className = 'permission-card';
        card.innerHTML = `
            <div class="class-name">${perm.target}</div>
            <div class="class-props">
                主体: ${perm.principals.map(p => p.role || p.user).join(', ')}<br>
                属性: ${perm.attributes.join(', ')}
            </div>
        `;
        container.appendChild(card);
    });
}

function renderRelationsDiagram() {
    const container = document.getElementById('relations-diagram');
    if (!container) return;

    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('width', '100%');
    svg.setAttribute('height', '300');

    const classes = Object.entries(state.schema.classes);
    const classCount = classes.length;
    const centerX = 400;
    const centerY = 150;
    const radius = 120;

    classes.forEach(([id, cls], i) => {
        const angle = (2 * Math.PI * i) / classCount - Math.PI / 2;
        const x = centerX + radius * Math.cos(angle);
        const y = centerY + radius * Math.sin(angle);

        const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
        circle.setAttribute('cx', x);
        circle.setAttribute('cy', y);
        circle.setAttribute('r', 40);
        circle.setAttribute('fill', '#334155');
        circle.setAttribute('stroke', '#475569');
        svg.appendChild(circle);

        const text = document.createElementNS('http://www.w3.org/2000/svg', 'text');
        text.setAttribute('x', x);
        text.setAttribute('y', y + 4);
        text.setAttribute('text-anchor', 'middle');
        text.setAttribute('fill', '#f8fafc');
        text.setAttribute('font-size', '12');
        text.textContent = cls.name;
        svg.appendChild(text);
    });

    Object.entries(state.schema.relations).forEach(([id, rel]) => {
        const sourceIdx = classes.findIndex(([k]) => k === rel.source);
        const targetIdx = classes.findIndex(([k]) => k === rel.target);

        if (sourceIdx >= 0 && targetIdx >= 0) {
            const angle1 = (2 * Math.PI * sourceIdx) / classCount - Math.PI / 2;
            const angle2 = (2 * Math.PI * targetIdx) / classCount - Math.PI / 2;

            const x1 = centerX + radius * Math.cos(angle1);
            const y1 = centerY + radius * Math.sin(angle1);
            const x2 = centerX + radius * Math.cos(angle2);
            const y2 = centerY + radius * Math.sin(angle2);

            const line = document.createElementNS('http://www.w3.org/2000/svg', 'line');
            line.setAttribute('x1', x1);
            line.setAttribute('y1', y1);
            line.setAttribute('x2', x2);
            line.setAttribute('y2', y2);
            line.setAttribute('stroke', '#2563eb');
            line.setAttribute('stroke-width', '2');
            svg.appendChild(line);
        }
    });

    container.appendChild(svg);
}

function updateSchemaJson() {
    const jsonEl = document.getElementById('schema-json');
    if (jsonEl) {
        jsonEl.textContent = JSON.stringify(state.schema, null, 2);
    }
}

function selectFunction(funcId) {
    state.selectedFunction = funcId;
    const func = state.schema.functions[funcId];

    document.querySelectorAll('.function-item').forEach(el => el.classList.remove('selected'));
    event.target.closest('.function-item').classList.add('selected');

    const configEl = document.getElementById('function-config');
    if (configEl) {
        configEl.innerHTML = `
            <div class="form-group">
                <label>函数名称</label>
                <input type="text" value="${func.name}" disabled>
            </div>
            <div class="form-group">
                <label>描述</label>
                <textarea disabled>${func.description}</textarea>
            </div>
            <div class="form-group">
                <label>输入参数</label>
                <div style="background: var(--bg-dark); padding: 12px; border-radius: 8px;">
                    ${func.input_attrs.join(', ')}
                </div>
            </div>
            ${func.conditions && func.conditions.length > 0 ? `
            <div class="form-group">
                <label>触发条件</label>
                <div style="background: var(--bg-dark); padding: 12px; border-radius: 8px;">
                    ${func.conditions.map(c => `${c.attr} ${c.op} ${c.value}`).join(', ')}
                </div>
            </div>
            ` : ''}
            ${func.uses_llm ? '<span style="color: var(--primary);">🤖 此函数使用 LLM 决策</span>' : ''}
        `;
    }
}

// ========================================
// 图数据
// ========================================
function generateGraphData() {
    const vertices = [];
    const edges = [];

    // 客户 (10个)
    const customerNames = ['张伟', '王芳', '李明', '赵丽', '刘洋', '陈静', '杨帆', '周涛', '吴敏', '郑强'];
    for (let i = 1; i <= 10; i++) {
        vertices.push({
            id: `c${i}`,
            class: 'telecom.customer',
            label: customerNames[i-1],
            attrs: {
                name: customerNames[i-1],
                phone: `138${String(10000000 + i).padStart(8, '0')}`,
                credit_score: Math.round(Math.random() * 300 + 500),
                balance: Math.round(Math.random() * 2000),
                risk_score: Math.round(Math.random() * 100)
            }
        });
    }

    // 账户 (10个)
    for (let i = 1; i <= 10; i++) {
        vertices.push({
            id: `a${i}`,
            class: 'telecom.account',
            label: `账户${String(i).padStart(4, '0')}`,
            attrs: {
                account_number: `ACC${String(10000 + i)}`,
                account_type: i % 2 === 0 ? 'postpaid' : 'prepaid',
                status: i === 3 ? 'suspended' : 'active',
                open_date: `2024-${String(Math.ceil(i/2)).padStart(2, '0')}-15`
            }
        });
        edges.push({ source: `c${i}`, target: `a${i}`, relation: 'owns_account' });
    }

    // 设备 (15个)
    for (let i = 1; i <= 15; i++) {
        vertices.push({
            id: `d${i}`,
            class: 'telecom.device',
            label: `设备${String(i).padStart(4, '0')}`,
            attrs: {
                imei: `861234${String(Math.floor(Math.random() * 10000000000)).padStart(15, '0')}`.substring(0, 15),
                device_type: ['smartphone', 'tablet', 'iot'][i % 3],
                brand: ['华为', '苹果', '小米', '三星', 'OPPO'][i % 5]
            }
        });
        edges.push({ source: `c${((i-1) % 10) + 1}`, target: `d${i}`, relation: 'uses_device' });
    }

    // 套餐 (5个)
    const plans = [
        { name: '5G畅享套餐', fee: 128, data: 1024 },
        { name: '5G极速套餐', fee: 198, data: 2048 },
        { name: '4G畅聊套餐', fee: 58, data: 512 },
        { name: '4G流量套餐', fee: 88, data: 768 },
        { name: '物联网套餐', fee: 30, data: 256 }
    ];
    for (let i = 1; i <= 5; i++) {
        vertices.push({
            id: `p${i}`,
            class: 'telecom.plan',
            label: plans[i-1].name,
            attrs: {
                plan_name: plans[i-1].name,
                monthly_fee: plans[i-1].fee,
                data_quota_mb: plans[i-1].data
            }
        });
        edges.push({ source: `a${i}`, target: `p${i}`, relation: 'subscribes_plan' });
    }

    // 订单 (12个)
    const orderTypes = ['new_subscription', 'plan_change', 'device_purchase', 'recharge'];
    const orderStatuses = ['pending', 'approved', 'rejected', 'completed'];
    for (let i = 1; i <= 12; i++) {
        vertices.push({
            id: `o${i}`,
            class: 'telecom.order',
            label: `订单${String(20000 + i)}`,
            attrs: {
                order_type: orderTypes[i % 4],
                amount: Math.round(Math.random() * 2000 + 100),
                status: orderStatuses[Math.floor(Math.random() * 4)],
                create_time: `2024-05-${String((i%28)+1).padStart(2, '0')} 10:30:${String(i).padStart(2, '0')}`
            }
        });
        edges.push({ source: `c${((i-1) % 10) + 1}`, target: `o${i}`, relation: 'places_order' });
    }

    // 基站 (6个)
    const towerLocations = [
        { name: '北京-朝阳', lat: 39.92, lon: 116.43 },
        { name: '北京-海淀', lat: 39.98, lon: 116.31 },
        { name: '上海-浦东', lat: 31.23, lon: 121.54 },
        { name: '广州-天河', lat: 23.16, lon: 113.36 },
        { name: '深圳-南山', lat: 22.53, lon: 113.93 },
        { name: '杭州-西湖', lat: 30.27, lon: 120.15 }
    ];
    for (let i = 1; i <= 6; i++) {
        vertices.push({
            id: `t${i}`,
            class: 'telecom.cell_tower',
            label: `基站-${towerLocations[i-1].name}`,
            attrs: {
                tower_id: `TW${String(1000 + i)}`,
                location: towerLocations[i-1].name,
                lat: towerLocations[i-1].lat,
                lon: towerLocations[i-1].lon,
                capacity: 500 + Math.round(Math.random() * 1500)
            }
        });
    }

    state.graph.vertices = vertices;
    state.graph.edges = edges;

    updateGraphStats();
    renderGraphVisualization();
    renderClassDistribution();
}

function updateGraphStats() {
    document.getElementById('stat-vertices').textContent = state.graph.vertices.length;
    document.getElementById('stat-edges').textContent = state.graph.edges.length;
    document.getElementById('stat-classes').textContent = Object.keys(state.schema.classes).length;
}

function renderClassDistribution() {
    const container = document.getElementById('class-distribution');
    if (!container) return;

    const counts = {};
    state.graph.vertices.forEach(v => {
        counts[v.class] = (counts[v.class] || 0) + 1;
    });

    container.innerHTML = Object.entries(counts).map(([cls, count]) => {
        const name = state.schema.classes[cls]?.name || cls;
        return `<div class="dist-item">
            <span class="dist-item-name">${name}</span>
            <span class="dist-item-count">${count}</span>
        </div>`;
    }).join('');
}

// ========================================
// 图可视化 - vis-network
// ========================================
let network = null;
let showLabels = true;
let physicsEnabled = true;

function renderGraphVisualization() {
    const container = document.getElementById('vis-network');
    if (!container) return;

    const vertices = state.graph.vertices;
    const edges = state.graph.edges;

    if (vertices.length === 0) return;

    // 节点颜色配置
    const classColors = {
        'telecom.customer': { background: '#2563eb', border: '#3b82f6', highlight: '#60a5fa' },
        'telecom.account': { background: '#10b981', border: '#34d399', highlight: '#6ee7b7' },
        'telecom.device': { background: '#f59e0b', border: '#fbbf24', highlight: '#fcd34d' },
        'telecom.plan': { background: '#8b5cf6', border: '#a78bfa', highlight: '#c4b5fd' },
        'telecom.cell_tower': { background: '#06b6d4', border: '#22d3ee', highlight: '#67e8f9' },
        'telecom.call_record': { background: '#ec4899', border: '#f472b6', highlight: '#f9a8d4' },
        'telecom.data_usage': { background: '#ef4444', border: '#f87171', highlight: '#fca5a5' },
        'telecom.order': { background: '#84cc16', border: '#a3e635', highlight: '#bef264' }
    };

    const relationColors = {
        'owns_account': '#10b981',
        'uses_device': '#f59e0b',
        'subscribes_plan': '#8b5cf6',
        'makes_call': '#ec4899',
        'uses_data': '#ef4444',
        'places_order': '#84cc16',
        'connects_to_tower': '#06b6d4'
    };

    // 构建 vis-network 数据
    const nodes = vertices.map(v => {
        const colors = classColors[v.class] || { background: '#64748b', border: '#94a3b8', highlight: '#cbd5e1' };
        return {
            id: v.id,
            label: showLabels ? v.label : '',
            title: `${v.label}\n${v.class.split('.').pop()}\n\n${Object.entries(v.attrs).map(([k, val]) => `${k}: ${val}`).join('\n')}`,
            group: v.class.split('.').pop(),
            shape: 'dot',
            size: v.class === 'telecom.customer' ? 30 :
                  v.class === 'telecom.order' ? 20 : 24,
            color: {
                background: colors.background,
                border: colors.border,
                highlight: { background: colors.highlight, border: colors.border }
            },
            font: { color: '#ffffff', size: 12, face: 'Arial' },
            shadow: { enabled: true, size: 15, x: 0, y: 3, color: 'rgba(0,0,0,0.3)' }
        };
    });

    const edgeData = edges.map(e => {
        const source = vertices.find(v => v.id === e.source);
        const target = vertices.find(v => v.id === e.target);
        return {
            id: `${e.source}-${e.target}-${Math.random()}`,
            from: e.source,
            to: e.target,
            title: e.relation.replace(/_/g, ' '),
            color: { color: relationColors[e.relation] || '#64748b', highlight: '#94a3b8' },
            width: 2,
            arrows: { to: { enabled: true, scaleFactor: 0.5 } },
            smooth: { type: 'continuous', roundness: 0.5 }
        };
    });

    const data = { nodes: new vis.DataSet(nodes), edges: new vis.DataSet(edgeData) };

    const options = {
        nodes: {
            borderWidth: 2,
            borderWidthSelected: 3
        },
        edges: {
            selectionWidth: 3
        },
        physics: {
            enabled: physicsEnabled,
            barnesHut: {
                gravitationalConstant: -3000,
                centralGravity: 0.3,
                springLength: 150,
                springConstant: 0.04,
                damping: 0.09
            },
            stabilization: { iterations: 200 }
        },
        interaction: {
            hover: true,
            tooltipDelay: 100,
            hideEdgesOnDrag: true,
            multiselect: true,
            navigationButtons: false,
            keyboard: true
        },
        layout: {
            improvedLayout: true
        }
    };

    // 销毁旧网络，创建新网络
    if (network) {
        network.destroy();
    }

    network = new vis.Network(container, data, options);

    // 事件处理
    network.on('click', function(params) {
        if (params.nodes.length > 0) {
            const nodeId = params.nodes[0];
            const vertex = vertices.find(v => v.id === nodeId);
            if (vertex) {
                showVertexDetail(vertex);
                // 高亮相关节点和边
                network.selectEdges(edgeData.filter(e => e.from === nodeId || e.to === nodeId).map(e => e.id));
            }
        }
    });

    network.on('doubleClick', function(params) {
        if (params.nodes.length > 0) {
            const nodeId = params.nodes[0];
            const vertex = vertices.find(v => v.id === nodeId);
            if (vertex) {
                // 双击聚焦并放大
                network.focus(nodeId, {
                    scale: 1.5,
                    animation: { duration: 500, easingFunction: 'easeInOutQuad' }
                });
            }
        }
    });

    // 更新统计
    document.getElementById('stat-nodes').textContent = vertices.length;
    document.getElementById('stat-edges').textContent = edges.length;
    document.getElementById('stat-physics').textContent = physicsEnabled ? 'ON' : 'OFF';
}

// 图控制函数
function graphZoomIn() {
    if (network) {
        const scale = network.getScale() * 1.2;
        network.moveTo({ scale: scale, animation: { duration: 300, easingFunction: 'easeInOutQuad' } });
    }
}

function graphZoomOut() {
    if (network) {
        const scale = network.getScale() * 0.8;
        network.moveTo({ scale: scale, animation: { duration: 300, easingFunction: 'easeInOutQuad' } });
    }
}

function graphFit() {
    if (network) {
        network.fit({ animation: { duration: 500, easingFunction: 'easeInOutQuad' } });
    }
}

function graphToggleLabels() {
    showLabels = !showLabels;
    if (network) {
        const nodes = network.body.data.nodes;
        nodes.forEach(node => {
            const vertex = state.graph.vertices.find(v => v.id === node.id);
            if (vertex) {
                node.label = showLabels ? vertex.label : '';
            }
        });
        nodes.update(nodes);
    }
    showToast(showLabels ? '显示标签' : '隐藏标签', 'info');
}

function graphTogglePhysics() {
    physicsEnabled = !physicsEnabled;
    if (network) {
        network.setOptions({ physics: { enabled: physicsEnabled } });
    }
    document.getElementById('stat-physics').textContent = physicsEnabled ? 'ON' : 'OFF';
    showToast(physicsEnabled ? '物理引擎开启' : '物理引擎关闭', 'info');
}

function showVertexDetail(vertex) {
    const resultsEl = document.getElementById('query-results');
    if (!resultsEl) return;

    const className = state.schema.classes[vertex.class]?.name || vertex.class;

    resultsEl.innerHTML = `
        <div style="padding: 16px; background: var(--bg-card); border-radius: 8px; border-left: 4px solid var(--primary);">
            <div style="display: flex; align-items: center; gap: 12px; margin-bottom: 12px;">
                <span style="font-size: 24px;">${getClassIcon(vertex.class)}</span>
                <div>
                    <h4 style="margin: 0; font-size: 16px;">${vertex.label}</h4>
                    <span style="font-size: 12px; color: var(--text-muted);">${className}</span>
                </div>
            </div>
            <div style="display: grid; grid-template-columns: repeat(2, 1fr); gap: 8px; font-size: 13px;">
                ${Object.entries(vertex.attrs).map(([k, v]) => `
                    <div style="background: var(--bg-dark); padding: 8px; border-radius: 4px;">
                        <span style="color: var(--text-muted); font-size: 11px;">${k}</span>
                        <div style="font-weight: 500; margin-top: 2px;">${v}</div>
                    </div>
                `).join('')}
            </div>
        </div>
    `;
}

function getClassIcon(classId) {
    const icons = {
        'telecom.customer': '👤',
        'telecom.account': '💳',
        'telecom.device': '📱',
        'telecom.plan': '📦',
        'telecom.cell_tower': '📡',
        'telecom.call_record': '📞',
        'telecom.data_usage': '📊',
        'telecom.order': '🛒'
    };
    return icons[classId] || '📌';
}

function queryByClass(classId) {
    const vertices = state.graph.vertices.filter(v => v.class === classId);
    const resultsEl = document.getElementById('query-results');

    if (!resultsEl) return;

    // 在图上高亮选中节点
    if (network) {
        const selectedIds = vertices.map(v => v.id);
        network.selectNodes(selectedIds, true);

        // 聚焦到选中区域
        if (vertices.length > 0) {
            const ids = selectedIds.slice(0, 1);
            if (ids.length > 0) {
                network.focus(ids[0], {
                    scale: 1.0,
                    animation: { duration: 500, easingFunction: 'easeInOutQuad' }
                });
            }
        }
    }

    if (vertices.length === 0) {
        resultsEl.innerHTML = '<p class="placeholder">无数据</p>';
        return;
    }

    const classIcons = {
        'telecom.customer': '👤',
        'telecom.account': '💳',
        'telecom.device': '📱',
        'telecom.plan': '📦',
        'telecom.cell_tower': '📡',
        'telecom.call_record': '📞',
        'telecom.data_usage': '📊',
        'telecom.order': '🛒'
    };

    resultsEl.innerHTML = vertices.slice(0, 10).map(v => `
        <div class="history-item" style="cursor: pointer; padding: 12px; margin-bottom: 8px; background: var(--bg-card); border-radius: 8px;" onclick="focusOnVertex('${v.id}')">
            <div style="display: flex; align-items: center; gap: 8px;">
                <span style="font-size: 20px;">${classIcons[v.class] || '📌'}</span>
                <div>
                    <div style="font-weight: 600;">${v.label}</div>
                    <div style="font-size: 11px; color: var(--text-muted);">
                        ${Object.entries(v.attrs).slice(0, 3).map(([k, val]) => `${k}: ${val}`).join(' | ')}
                    </div>
                </div>
            </div>
        </div>
    `).join('');

    if (vertices.length > 10) {
        resultsEl.innerHTML += `<p style="text-align: center; color: var(--text-muted); font-size: 12px;">...还有 ${vertices.length - 10} 条记录，点击查看更多</p>`;
    }
}

function focusOnVertex(vertexId) {
    if (network) {
        network.focus(vertexId, {
            scale: 1.5,
            animation: { duration: 500, easingFunction: 'easeInOutQuad' }
        });
        network.selectNodes([vertexId], true);
    }
    const vertex = state.graph.vertices.find(v => v.id === vertexId);
    if (vertex) {
        showVertexDetail(vertex);
    }
}

function executeQuery() {
    const query = document.getElementById('cypher-query').value;
    showToast(`执行查询: ${query.substring(0, 50)}...`, 'success');

    setTimeout(() => {
        queryByClass('telecom.customer');
        showToast('查询完成', 'success');
    }, 500);
}

// ========================================
// 时序聚合
// ========================================
function runTemporalAgg() {
    const entity = document.getElementById('temporal-entity').value;
    const granularity = document.getElementById('temporal-granularity').value;
    const aggType = document.getElementById('temporal-agg-type').value;
    const range = parseInt(document.getElementById('temporal-range').value);

    showToast(`运行 ${aggType} 聚合 (${granularity}, ${range}天)`, 'success');

    const results = [];
    for (let i = range; i >= 0; i--) {
        results.push({
            window: i === 0 ? '今天' : `${i}天前`,
            value: Math.round(Math.random() * 100000 + 10000),
            count: Math.round(Math.random() * 500 + 100)
        });
    }

    const tbody = document.getElementById('temporal-results-body');
    if (tbody) {
        tbody.innerHTML = results.map(r => `
            <tr>
                <td>${r.window}</td>
                <td>${r.value.toLocaleString()}</td>
                <td>${r.count}</td>
            </tr>
        `).join('');
    }

    renderTemporalChart(results);
}

function renderTemporalChart(data) {
    const chartEl = document.getElementById('temporal-chart');
    if (!chartEl) return;

    const maxValue = Math.max(...data.map(d => d.value));
    const totalValue = data.reduce((sum, d) => sum + d.value, 0);
    const avgValue = totalValue / data.length;

    chartEl.innerHTML = `
        <div class="chart-header">
            <div class="chart-title">📈 时序聚合趋势</div>
            <div class="chart-legend">
                <div class="chart-legend-item">
                    <div class="chart-legend-dot" style="background: var(--primary);"></div>
                    <span>聚合值</span>
                </div>
            </div>
        </div>
        <div class="chart-area">
            <div class="chart-bars">
                ${data.map(d => `
                    <div class="chart-bar-container">
                        <div class="chart-bar" style="height: ${Math.max(5, (d.value / maxValue) * 100)}%;">
                            <div class="chart-bar-tooltip">
                                <strong>${d.window}</strong><br>
                                聚合值: ${d.value.toLocaleString()}<br>
                                样本数: ${d.count}
                            </div>
                        </div>
                    </div>
                `).join('')}
            </div>
            <div class="chart-x-labels">
                ${data.map(d => `<div class="chart-x-label">${d.window}</div>`).join('')}
            </div>
        </div>
        <div class="chart-summary">
            <div class="chart-summary-item">
                <div class="chart-summary-value">${totalValue.toLocaleString()}</div>
                <div class="chart-summary-label">总聚合值</div>
            </div>
            <div class="chart-summary-item">
                <div class="chart-summary-value">${Math.round(avgValue).toLocaleString()}</div>
                <div class="chart-summary-label">日均</div>
            </div>
            <div class="chart-summary-item">
                <div class="chart-summary-value">${Math.max(...data.map(d => d.value)).toLocaleString()}</div>
                <div class="chart-summary-label">峰值</div>
            </div>
            <div class="chart-summary-item">
                <div class="chart-summary-value">${data.length}</div>
                <div class="chart-summary-label">数据点</div>
            </div>
        </div>
    `;
}

// ========================================
// 行动函数
// ========================================
function executeFunction() {
    if (!state.selectedFunction) {
        showToast('请先选择函数', 'warning');
        return;
    }

    const func = state.schema.functions[state.selectedFunction];
    showToast(`执行函数: ${func.name}`, 'success');

    setTimeout(() => {
        const result = {
            success: true,
            output: func.uses_llm
                ? { decision: Math.random() > 0.3 ? 'approved' : 'denied', confidence: (0.8 + Math.random() * 0.2).toFixed(2), reason: '基于信用评分和订单金额综合判断' }
                : { result: Math.round(Math.random() * 1000), status: 'success' }
        };

        state.executionHistory.unshift({
            time: new Date().toLocaleTimeString(),
            function: func.name,
            result: JSON.stringify(result.output)
        });

        renderExecutionHistory();
        showToast(`执行完成: ${typeof result.output === 'object' ? JSON.stringify(result.output) : result.output}`, 'success');
    }, 1000);
}

function renderExecutionHistory() {
    const container = document.getElementById('execution-history');
    if (!container) return;

    container.innerHTML = state.executionHistory.slice(0, 10).map(h => `
        <div class="history-item">
            <div class="history-time">${h.time}</div>
            <div class="history-result">${h.function}: ${h.result}</div>
        </div>
    `).join('') || '<p class="placeholder">暂无执行历史</p>';
}

// ========================================
// 沙箱
// ========================================
function createSandbox() {
    const name = document.getElementById('sandbox-name').value || `沙箱_${Date.now()}`;
    const strategy = document.getElementById('sandbox-strategy').value;
    const ttl = document.getElementById('sandbox-ttl').value;

    const sandbox = {
        id: `sb_${Date.now()}`,
        name: name,
        strategy: strategy,
        ttl: ttl,
        createdAt: new Date().toLocaleTimeString(),
        status: 'running'
    };

    state.sandboxes.push(sandbox);
    renderSandboxes();
    showToast(`沙箱 "${name}" 创建成功 (<500ms)`, 'success');
}

function renderSandboxes() {
    const listEl = document.getElementById('sandboxes-list');
    const selectEl = document.getElementById('sim-sandbox');

    if (listEl) {
        listEl.innerHTML = state.sandboxes.map(sb => `
            <div class="sandbox-item">
                <div>
                    <div class="sandbox-item-name">${sb.name}</div>
                    <div class="sandbox-item-meta">${sb.strategy === 'action' ? '轻量级' : '全量'} | TTL: ${sb.ttl}h | ${sb.createdAt}</div>
                </div>
                <button class="btn btn-sm btn-danger" onclick="deleteSandbox('${sb.id}')">删除</button>
            </div>
        `).join('') || '<p class="placeholder">暂无沙箱，点击下方创建</p>';
    }

    if (selectEl) {
        selectEl.innerHTML = state.sandboxes.map(sb =>
            `<option value="${sb.id}">${sb.name}</option>`
        ).join('') || '<option value="">无可用沙箱</option>';
    }

    document.getElementById('sandbox-count').textContent = state.sandboxes.length;
}

function deleteSandbox(id) {
    state.sandboxes = state.sandboxes.filter(sb => sb.id !== id);
    renderSandboxes();
    showToast('沙箱已删除', 'success');
}

function runSimulation() {
    const sandboxId = document.getElementById('sim-sandbox').value;
    const hypothesis = document.getElementById('sim-hypothesis').value;

    if (!sandboxId) {
        showToast('请先创建沙箱', 'warning');
        return;
    }

    // 显示加载状态
    document.getElementById('sim-results').innerHTML = `
        <div style="text-align: center; padding: 60px 20px;">
            <div style="font-size: 48px; margin-bottom: 16px;">🧠</div>
            <div style="font-size: 18px; font-weight: 600; margin-bottom: 8px;">正在推理中...</div>
            <div style="font-size: 13px; color: var(--text-muted);">因果链传导分析</div>
            <div style="margin-top: 20px; display: flex; justify-content: center; gap: 8px;">
                <div class="loading-dot"></div>
                <div class="loading-dot" style="animation-delay: 0.2s"></div>
                <div class="loading-dot" style="animation-delay: 0.4s"></div>
            </div>
        </div>
    `;

    showToast('🔮 正在推理推演因果传导链...', 'info');

    setTimeout(() => {
        // 模拟推理结果
        const chainSteps = [
            {
                step: 1,
                icon: '📊',
                title: '信用评分变更',
                desc: '张伟的信用评分从 650 提升至 750',
                trigger: '手动调整假设'
            },
            {
                step: 2,
                icon: '📈',
                title: '风险等级重新评估',
                desc: '风险等级从 "中等" 下调至 "低"',
                trigger: 'risk_score 函数触发'
            },
            {
                step: 3,
                icon: '✅',
                title: '触发订单审批',
                desc: '系统自动触发 approve_order 函数',
                trigger: 'risk_score < 70'
            },
            {
                step: 4,
                icon: '🤖',
                title: 'LLM 决策分析',
                desc: '综合信用评分 750、订单金额 2000 元，判定可批准',
                trigger: 'LLM: telecom.approve_order'
            },
            {
                step: 5,
                icon: '📝',
                title: '更新订单状态',
                desc: '订单状态从 "pending" 变更为 "approved"',
                trigger: '自动状态更新'
            }
        ];

        const results = {
            changedEntities: 5,
            triggeredFunctions: 3,
            executionTime: 847,
            status: 'success',
            decision: 'approved',
            decisionReason: '信用评分 750 > 阈值 650，订单金额 2000 < 阈值 5000',
            diff: {
                added: 1,
                modified: 3,
                deleted: 0
            },
            chain: chainSteps
        };

        document.getElementById('sim-results').innerHTML = `
            <div class="sim-result-header">
                <div class="sim-result-icon">${results.decision === 'approved' ? '✅' : '❌'}</div>
                <div>
                    <div class="sim-result-title">${results.decision === 'approved' ? '审批通过' : '审批拒绝'}</div>
                    <div class="sim-result-subtitle">推理耗时 ${results.executionTime}ms</div>
                </div>
            </div>

            <div class="sim-stats-grid">
                <div class="sim-stat-card">
                    <div class="sim-stat-value">${results.changedEntities}</div>
                    <div class="sim-stat-label">影响实体数</div>
                </div>
                <div class="sim-stat-card">
                    <div class="sim-stat-value">${results.triggeredFunctions}</div>
                    <div class="sim-stat-label">触发函数</div>
                </div>
                <div class="sim-stat-card">
                    <div class="sim-stat-value">${results.chain.length}</div>
                    <div class="sim-stat-label">传导步骤</div>
                </div>
            </div>

            <div class="sim-chain">
                <div class="sim-chain-title">🔗 因果传导链</div>
                ${results.chain.map(step => `
                    <div class="sim-chain-step">
                        <div class="sim-step-num">${step.step}</div>
                        <div class="sim-step-content">
                            <div class="sim-step-title">${step.icon} ${step.title}</div>
                            <div class="sim-step-desc">${step.desc}</div>
                            <div class="sim-step-trigger">⚡ ${step.trigger}</div>
                        </div>
                    </div>
                `).join('')}
            </div>

            <div class="sim-diff">
                <div class="sim-diff-title">📊 状态变更明细</div>
                <div class="sim-diff-item">
                    <span class="sim-diff-badge add">+${results.diff.added}</span>
                    <span>新增: 审批记录</span>
                </div>
                <div class="sim-diff-item">
                    <span class="sim-diff-badge modify">~${results.diff.modified}</span>
                    <span>修改: 订单状态、信用评分、风险等级</span>
                </div>
                <div class="sim-diff-item">
                    <span class="sim-diff-badge delete">-${results.diff.deleted}</span>
                    <span>删除: 无</span>
                </div>
            </div>

            <div style="margin-top: 16px; padding: 12px; background: var(--bg-dark); border-radius: 8px;">
                <div style="font-size: 11px; color: var(--text-muted); margin-bottom: 8px;">💡 LLM 决策依据</div>
                <div style="font-size: 13px; line-height: 1.6;">
                    客户张伟当前信用评分为 <strong style="color: var(--success);">750 分</strong>，
                    订单金额为 <strong style="color: var(--warning);">2000 元</strong>。
                    根据内置规则：信用评分 ≥ 650 且金额 ≤ 5000 元时自动通过审批。
                    因此判定结果为 <strong style="color: var(--success);">✅ 审批通过</strong>。
                </div>
            </div>
        `;

        showToast('✅ 推演完成 - 审批通过', 'success');
    }, 2500);
}

// ========================================
// 因果追踪
// ========================================
function generateCausalEvents() {
    state.causalEvents = [
        { id: 1, type: 'late_payment', desc: '客户逾期付款（张伟名下账户）', time: '10:30:15', cause: null, effect: 'risk_increase' },
        { id: 2, type: 'risk_increase', desc: '风险评分上升至 85 分', time: '10:30:20', cause: 1, effect: 'credit_review' },
        { id: 3, type: 'credit_review', desc: '触发自动信用审查机制', time: '10:30:25', cause: 2, effect: 'limit_reduction' },
        { id: 4, type: 'limit_reduction', desc: '信用额度从 10000 降至 5000', time: '10:30:30', cause: 3, effect: 'sms_notification' },
        { id: 5, type: 'sms_notification', desc: '系统发送短信通知客户', time: '10:30:35', cause: 4, effect: 'order_rejection' },
        { id: 6, type: 'order_rejection', desc: '新订单申请被自动拒绝', time: '10:30:40', cause: 5, effect: null }
    ];

    renderCausalEvents();
    renderCausalChain();
}

function renderCausalEvents() {
    const container = document.getElementById('causal-events');
    if (!container) return;

    container.innerHTML = state.causalEvents.map(e => `
        <div class="event-item" onclick="selectCausalEvent(${e.id})">
            <div class="event-type">${getEventIcon(e.type)} ${e.type.replace(/_/g, ' ')}</div>
            <div class="event-desc">${e.desc}</div>
            <div style="font-size: 10px; color: var(--text-muted); margin-top: 4px;">${e.time}</div>
        </div>
    `).join('');
}

function getEventIcon(type) {
    const icons = {
        'late_payment': '💰',
        'risk_increase': '📈',
        'credit_review': '🔍',
        'limit_reduction': '📉',
        'sms_notification': '📱',
        'order_rejection': '❌'
    };
    return icons[type] || '🔄';
}

function renderCausalChain() {
    const svg = document.getElementById('causal-svg');
    if (!svg) return;

    svg.innerHTML = '';

    const events = state.causalEvents;
    if (events.length === 0) return;

    const svgNS = 'http://www.w3.org/2000/svg';
    const width = 900;
    const height = 350;

    const colors = {
        'late_payment': '#ef4444',
        'risk_increase': '#f59e0b',
        'credit_review': '#8b5cf6',
        'limit_reduction': '#ec4899',
        'sms_notification': '#06b6d4',
        'order_rejection': '#ef4444'
    };

    const startX = 80;
    const y = 120;
    const spacing = Math.min(150, (width - 160) / Math.max(events.length - 1, 1));

    // 背景网格
    for (let i = 0; i < 4; i++) {
        const line = document.createElementNS(svgNS, 'line');
        line.setAttribute('x1', '0');
        line.setAttribute('y1', String(i * 80));
        line.setAttribute('x2', String(width));
        line.setAttribute('y2', String(i * 80));
        line.setAttribute('stroke', '#1e293b');
        line.setAttribute('stroke-width', '1');
        svg.appendChild(line);
    }

    events.forEach((e, i) => {
        const x = startX + i * spacing;
        const color = colors[e.type] || '#2563eb';

        // 发光效果
        const glow = document.createElementNS(svgNS, 'circle');
        glow.setAttribute('cx', x);
        glow.setAttribute('cy', y);
        glow.setAttribute('r', '42');
        glow.setAttribute('fill', 'none');
        glow.setAttribute('stroke', color);
        glow.setAttribute('stroke-width', '2');
        glow.setAttribute('opacity', '0.3');
        svg.appendChild(glow);

        // 主节点
        const circle = document.createElementNS(svgNS, 'circle');
        circle.setAttribute('cx', x);
        circle.setAttribute('cy', y);
        circle.setAttribute('r', '35');
        circle.setAttribute('fill', color);
        circle.setAttribute('stroke', '#fff');
        circle.setAttribute('stroke-width', '2');
        circle.setAttribute('cursor', 'pointer');
        circle.style.filter = `drop-shadow(0 0 8px ${color})`;
        circle.onclick = () => selectCausalEvent(e.id);
        svg.appendChild(circle);

        // 图标
        const icon = document.createElementNS(svgNS, 'text');
        icon.setAttribute('x', x);
        icon.setAttribute('y', y + 6);
        icon.setAttribute('text-anchor', 'middle');
        icon.setAttribute('font-size', '20');
        icon.textContent = getEventIcon(e.type);
        svg.appendChild(icon);

        // 类型标签
        const typeLabel = document.createElementNS(svgNS, 'text');
        typeLabel.setAttribute('x', x);
        typeLabel.setAttribute('y', y - 50);
        typeLabel.setAttribute('text-anchor', 'middle');
        typeLabel.setAttribute('fill', color);
        typeLabel.setAttribute('font-size', '11');
        typeLabel.setAttribute('font-weight', 'bold');
        typeLabel.textContent = e.type.replace(/_/g, ' ').toUpperCase();
        svg.appendChild(typeLabel);

        // 时间戳
        const timeLabel = document.createElementNS(svgNS, 'text');
        timeLabel.setAttribute('x', x);
        timeLabel.setAttribute('y', y + 65);
        timeLabel.setAttribute('text-anchor', 'middle');
        timeLabel.setAttribute('fill', '#64748b');
        timeLabel.setAttribute('font-size', '10');
        timeLabel.textContent = e.time;
        svg.appendChild(timeLabel);

        // 描述
        const descLabel = document.createElementNS(svgNS, 'text');
        descLabel.setAttribute('x', x);
        descLabel.setAttribute('y', y + 82);
        descLabel.setAttribute('text-anchor', 'middle');
        descLabel.setAttribute('fill', '#94a3b8');
        descLabel.setAttribute('font-size', '10');
        descLabel.textContent = e.desc.length > 18 ? e.desc.substring(0, 18) + '...' : e.desc;
        svg.appendChild(descLabel);

        // 连接箭头
        if (i < events.length - 1) {
            const line = document.createElementNS(svgNS, 'line');
            line.setAttribute('x1', String(x + 38));
            line.setAttribute('y1', String(y));
            line.setAttribute('x2', String(startX + (i + 1) * spacing - 38));
            line.setAttribute('y2', String(y));
            line.setAttribute('stroke', '#475569');
            line.setAttribute('stroke-width', '3');
            svg.appendChild(line);

            const arrow = document.createElementNS(svgNS, 'polygon');
            arrow.setAttribute('points', `${startX + (i + 1) * spacing - 38},${y - 5} ${startX + (i + 1) * spacing - 28},${y} ${startX + (i + 1) * spacing - 38},${y + 5}`);
            arrow.setAttribute('fill', '#475569');
            svg.appendChild(arrow);
        }
    });
}

function selectCausalEvent(id) {
    const event = state.causalEvents.find(e => e.id === id);
    if (!event) return;

    const effectEvent = state.causalEvents.find(e => e.type === event.effect);
    const causeEvent = event.cause ? state.causalEvents.find(e => e.id === event.cause) : null;

    const color = {
        'late_payment': '#ef4444',
        'risk_increase': '#f59e0b',
        'credit_review': '#8b5cf6',
        'limit_reduction': '#ec4899',
        'sms_notification': '#06b6d4',
        'order_rejection': '#ef4444'
    }[event.type] || '#2563eb';

    document.getElementById('causal-explanation').innerHTML = `
        <div style="display: flex; align-items: center; gap: 12px; margin-bottom: 16px;">
            <span style="font-size: 40px;">${getEventIcon(event.type)}</span>
            <div>
                <div style="font-size: 20px; font-weight: bold; color: ${color};">${event.type.replace(/_/g, ' ').toUpperCase()}</div>
                <div style="font-size: 12px; color: #64748b;">${event.time}</div>
            </div>
        </div>
        <div style="background: var(--bg-card); padding: 16px; border-radius: 8px; margin-bottom: 12px;">
            <div style="font-size: 14px; line-height: 1.8;">${event.desc}</div>
        </div>
        <div style="display: grid; grid-template-columns: 1fr 1fr; gap: 12px;">
            <div style="background: var(--bg-dark); padding: 12px; border-radius: 8px;">
                <div style="font-size: 11px; color: #64748b; margin-bottom: 4px;">⬆️ 原因事件</div>
                <div style="font-size: 13px;">${causeEvent ? causeEvent.desc : '<span style="color: #10b981;">根事件 (无前置原因)</span>'}</div>
            </div>
            <div style="background: var(--bg-dark); padding: 12px; border-radius: 8px;">
                <div style="font-size: 11px; color: #64748b; margin-bottom: 4px;">⬇️ 结果事件</div>
                <div style="font-size: 13px;">${effectEvent ? effectEvent.desc : '<span style="color: #ef4444;">终态事件 (无后续结果)</span>'}</div>
            </div>
        </div>
    `;
}

function explainCausal() {
    showToast('LLM 正在生成因果解释...', 'success');

    setTimeout(() => {
        document.getElementById('causal-explanation').innerHTML = `
            <div style="padding: 16px; background: var(--bg-card); border-radius: 8px; border-left: 4px solid var(--primary);">
                <div style="font-size: 16px; font-weight: bold; margin-bottom: 12px;">🤖 LLM 因果解释</div>
                <p style="line-height: 1.8; margin-bottom: 12px;">
                    这是一个典型的<strong style="color: var(--danger);">金融风险传导链</strong>。事件链如下：
                </p>
                <ol style="line-height: 2; padding-left: 20px; color: var(--text-secondary);">
                    <li><strong>客户逾期付款</strong> - 张伟名下账户未能按时还款</li>
                    <li><strong>风险评分上升</strong> - 系统根据历史行为将风险评分从 45 提升至 85</li>
                    <li><strong>触发信用审查</strong> - 风险评分超过阈值，触发自动审查流程</li>
                    <li><strong>信用额度降低</strong> - 审查结果确认风险等级上升，自动调降额度</li>
                    <li><strong>发送通知</strong> - 系统通过短信通知客户额度变更</li>
                    <li><strong>订单拒绝</strong> - 新订单申请因额度不足被自动拒绝</li>
                </ol>
                <p style="margin-top: 12px; padding: 12px; background: var(--bg-dark); border-radius: 4px; font-size: 13px;">
                    🔄 <strong>因果链深度:</strong> 6 步 | <strong>传导时间:</strong> 25 秒 | <strong>影响实体:</strong> 3 个
                </p>
            </div>
        `;
    }, 2000);
}

// ========================================
// OLAP
// ========================================
function olapDrillDown() {
    showToast('执行钻取操作 (从城市钻取到区县)...', 'success');
    setTimeout(() => {
        const data = [
            { region: '北京-朝阳区', plan: '后付费', revenue: 8234, count: 72 },
            { region: '北京-朝阳区', plan: '预付费', revenue: 3122, count: 45 },
            { region: '北京-海淀区', plan: '后付费', revenue: 6543, count: 58 },
            { region: '北京-海淀区', plan: '预付费', revenue: 2876, count: 38 },
            { region: '上海-浦东', plan: '后付费', revenue: 9123, count: 82 },
            { region: '上海-浦东', plan: '预付费', revenue: 4234, count: 52 },
            { region: '上海-浦西', plan: '后付费', revenue: 7532, count: 68 },
            { region: '上海-浦西', plan: '预付费', revenue: 3567, count: 42 },
            { region: '广州-天河区', plan: '后付费', revenue: 5893, count: 53 },
            { region: '广州-天河区', plan: '预付费', revenue: 2456, count: 32 }
        ];
        renderOlapResults(data);
    }, 800);
}

function olapRollUp() {
    showToast('执行上卷操作 (从区县汇总到城市)...', 'success');
    setTimeout(() => {
        const data = [
            { city: '北京', revenue: 21775, count: 213, avg_revenue: 102.2 },
            { city: '上海', revenue: 24456, count: 244, avg_revenue: 100.2 },
            { city: '广州', revenue: 11234, count: 112, avg_revenue: 100.3 },
            { city: '深圳', revenue: 15678, count: 156, avg_revenue: 100.5 }
        ];
        renderOlapResults(data);
    }, 800);
}

function olapSlice() {
    showToast('执行切片操作 (plan_type = 后付费)...', 'success');
    setTimeout(() => {
        const data = [
            { city: '北京', plan: '后付费', revenue: 14777, count: 130 },
            { city: '上海', plan: '后付费', revenue: 16655, count: 150 },
            { city: '广州', plan: '后付费', revenue: 7890, count: 85 },
            { city: '深圳', plan: '后付费', revenue: 10356, count: 106 }
        ];
        renderOlapResults(data);
    }, 800);
}

function olapDice() {
    showToast('执行切块操作 (revenue > 10000)...', 'success');
    setTimeout(() => {
        const data = [
            { city: '北京', revenue: 21775, count: 213, status: '✅ 达标' },
            { city: '上海', revenue: 24456, count: 244, status: '✅ 达标' },
            { city: '深圳', revenue: 15678, count: 156, status: '✅ 达标' }
        ];
        renderOlapResults(data);
    }, 800);
}

function renderOlapResults(data) {
    const container = document.getElementById('olap-results-cards');
    if (!container || !data || data.length === 0) return;

    const totalRevenue = data.reduce((sum, r) => sum + (r.revenue || 0), 0);
    const totalCount = data.reduce((sum, r) => sum + (r.count || 0), 0);
    const avgRevenue = Math.round(totalRevenue / data.length);

    // 生成数据卡片
    const cardsHtml = data.map((item, idx) => {
        const rank = idx + 1;
        const rankIcon = rank === 1 ? '🥇' : rank === 2 ? '🥈' : rank === 3 ? '🥉' : `${rank}`;
        const rankColor = rank === 1 ? '#fbbf24' : rank === 2 ? '#9ca3af' : rank === 3 ? '#cd7f32' : '#64748b';

        return `
            <div class="olap-result-card" style="border-left-color: ${rankColor};">
                <div class="olap-result-header">
                    <div class="olap-result-title">
                        <span style="font-size: 24px;">${rankIcon}</span>
                        <span>${item.city || item.region || `区域 ${idx + 1}`}</span>
                        ${item.plan ? `<span style="font-size: 12px; color: var(--text-muted);">(${item.plan})</span>` : ''}
                    </div>
                    ${item.status ? `<span class="olap-result-badge success">${item.status}</span>` : ''}
                </div>
                <div class="olap-result-metrics">
                    <div class="olap-metric">
                        <div class="olap-metric-value">${(item.revenue || 0).toLocaleString()}</div>
                        <div class="olap-metric-label">收入 (元)</div>
                    </div>
                    <div class="olap-metric">
                        <div class="olap-metric-value">${item.count || 0}</div>
                        <div class="olap-metric-label">客户数</div>
                    </div>
                    <div class="olap-metric">
                        <div class="olap-metric-value">${item.revenue && item.count ? Math.round(item.revenue / item.count) : '-'}</div>
                        <div class="olap-metric-label">人均 (元)</div>
                    </div>
                </div>
            </div>
        `;
    }).join('');

    // 汇总统计
    const summaryHtml = `
        <div style="background: linear-gradient(135deg, var(--primary), #8b5cf6); border-radius: 12px; padding: 20px; margin-bottom: 16px; color: white;">
            <div style="display: flex; justify-content: space-between; align-items: center;">
                <div>
                    <div style="font-size: 14px; opacity: 0.9;">📊 汇总统计</div>
                    <div style="font-size: 24px; font-weight: 700; margin-top: 4px;">${totalRevenue.toLocaleString()} 元</div>
                    <div style="font-size: 12px; opacity: 0.8;">总收入</div>
                </div>
                <div style="text-align: right;">
                    <div style="font-size: 14px;">${data.length} 个区域</div>
                    <div style="font-size: 14px;">${totalCount} 位客户</div>
                    <div style="font-size: 14px;">人均 ${avgRevenue} 元</div>
                </div>
            </div>
        </div>
    `;

    container.innerHTML = summaryHtml + cardsHtml;

    showToast(`✅ 查询完成: ${data.length} 个区域, 总收入 ${totalRevenue.toLocaleString()} 元`, 'success');
}

// ========================================
// 工具函数
// ========================================
function showToast(message, type = 'info') {
    const container = document.getElementById('toast-container');
    const toast = document.createElement('div');
    toast.className = `toast ${type}`;
    toast.textContent = message;
    container.appendChild(toast);

    setTimeout(() => {
        toast.remove();
    }, 3000);
}

function updateStatusTime() {
    const timeEl = document.getElementById('status-time');
    if (timeEl) {
        timeEl.textContent = new Date().toLocaleString('zh-CN');
    }
}

function saveConfig() {
    showToast('配置已保存', 'success');
}

function runDemo() {
    showToast('开始运行完整演示...', 'success');

    setTimeout(() => loadTelecomSchema(), 500);
    setTimeout(() => queryByClass('telecom.customer'), 1000);
    setTimeout(() => runTemporalAgg(), 1500);
    setTimeout(() => {
        state.selectedFunction = 'telecom.approve_order';
        selectFunction('telecom.approve_order');
    }, 2000);
    setTimeout(() => executeFunction(), 2500);
    setTimeout(() => createSandbox(), 3000);
    setTimeout(() => runSimulation(), 3500);
    setTimeout(() => {
        generateCausalEvents();
        selectCausalEvent(1);
    }, 4000);
    setTimeout(() => olapRollUp(), 4500);
}

function addClass() { showToast('添加实体类功能', 'info'); }
function addRelation() { showToast('添加关系功能', 'info'); }
function addFunction() { showToast('添加函数功能', 'info'); }
function addAxiom() { showToast('添加约束功能', 'info'); }
function addPermission() { showToast('添加权限功能', 'info'); }
function addDimension() { showToast('添加维度功能', 'info'); }
function addMeasure() { showToast('添加度量功能', 'info'); }
function removeDim(el) { el.parentElement.remove(); }
function removeMeasure(el) { el.parentElement.remove(); }
function createCube() { showToast('创建立方体', 'info'); }
function zoomIn() { showToast('放大', 'info'); }
function zoomOut() { showToast('缩小', 'info'); }
function resetView() { showToast('重置视图', 'info'); }
function toggleLabels() { showToast('切换标签', 'info'); }
function explainQuery() { showToast('EXPLAIN 分析中...', 'info'); }
function copySchemaJson() {
    const json = document.getElementById('schema-json').textContent;
    navigator.clipboard.writeText(json);
    showToast('已复制到剪贴板', 'success');
}
