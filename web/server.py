#!/usr/bin/env python3
"""
AbutionGraph MVP - Simple HTTP Server
Serves the web UI and simulates backend API
"""

import json
import time
import random
from http.server import HTTPServer, SimpleHTTPRequestHandler
from urllib.parse import urlparse, parse_qs
import os

PORT = 8080

class AbutionGraphHandler(SimpleHTTPRequestHandler):
    def do_GET(self):
        # Serve static files
        if self.path.startswith('/css/') or self.path.startswith('/js/'):
            return super().do_GET()
        
        if self.path == '/' or self.path == '/index.html':
            self.path = '/index.html'
            return super().do_GET()
        
        # API endpoints
        if self.path.startswith('/api/'):
            self.handle_api()
            return
        
        self.send_response(404)
        self.end_headers()
        self.wfile.write(b'Not Found')

    def handle_api(self):
        parsed = urlparse(self.path)
        path = parsed.path

        # Schema API
        if path == '/api/schema':
            self.send_json(self.get_schema())
        elif path == '/api/schema/compile':
            self.send_json(self.compile_schema())
        elif path == '/api/schema/classes':
            self.send_json(list(self.get_schema()['classes'].keys()))
        
        # Graph API
        elif path == '/api/graph/stats':
            self.send_json(self.get_graph_stats())
        elif path == '/api/graph/vertices':
            self.send_json(self.get_vertices())
        elif path == '/api/graph/edges':
            self.send_json(self.get_edges())
        elif path.startswith('/api/graph/query'):
            self.send_json(self.execute_graph_query())
        
        # Temporal API
        elif path == '/api/temporal/aggregate':
            time.sleep(0.5)  # Simulate processing
            self.send_json(self.get_temporal_result())
        
        # Action API
        elif path == '/api/actions':
            self.send_json(self.get_actions())
        elif path == '/api/actions/execute':
            time.sleep(1)  # Simulate execution
            self.send_json(self.execute_action())
        
        # Sandbox API
        elif path == '/api/sandboxes':
            self.send_json(self.get_sandboxes())
        elif path == '/api/sandboxes/create':
            self.send_json(self.create_sandbox())
        elif path == '/api/sandboxes/simulate':
            time.sleep(1.5)
            self.send_json(self.run_simulation())
        
        # Causal API
        elif path == '/api/causal/events':
            self.send_json(self.get_causal_events())
        elif path == '/api/causal/track':
            self.send_json(self.track_causal_chain())
        elif path == '/api/causal/explain':
            time.sleep(2)
            self.send_json(self.explain_causal())
        
        # OLAP API
        elif path == '/api/olap/cubes':
            self.send_json(self.get_cubes())
        elif path == '/api/olap/query':
            self.send_json(self.execute_olap_query())
        
        else:
            self.send_json({'error': 'Unknown endpoint'}, status=404)

    def send_json(self, data, status=200):
        self.send_response(status)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Access-Control-Allow-Origin', '*')
        self.end_headers()
        self.wfile.write(json.dumps(data).encode())

    def get_schema(self):
        return {
            'classes': {
                'telecom.customer': {
                    'name': '客户',
                    'attributes': [
                        {'name': 'name', 'type': 'String', 'required': True},
                        {'name': 'phone_number', 'type': 'String', 'required': True},
                        {'name': 'credit_score', 'type': 'Integer', 'default': 700},
                        {'name': 'balance', 'type': 'Float', 'default': 0.0},
                        {'name': 'risk_score', 'type': 'Float', 'default': 0.0}
                    ],
                    'temporal': False
                },
                'telecom.account': {
                    'name': '账户',
                    'attributes': [
                        {'name': 'account_number', 'type': 'String', 'required': True},
                        {'name': 'account_type', 'type': 'Enum', 'values': ['prepaid', 'postpaid']},
                        {'name': 'status', 'type': 'Enum', 'values': ['active', 'suspended', 'closed']}
                    ],
                    'temporal': False
                },
                'telecom.device': {
                    'name': '设备',
                    'attributes': [
                        {'name': 'imei', 'type': 'String', 'required': True},
                        {'name': 'device_type', 'type': 'Enum', 'values': ['smartphone', 'tablet', 'iot']}
                    ],
                    'temporal': True
                },
                'telecom.order': {
                    'name': '订单',
                    'attributes': [
                        {'name': 'order_type', 'type': 'Enum', 'values': ['new_subscription', 'plan_change', 'device_purchase', 'recharge']},
                        {'name': 'amount', 'type': 'Float', 'default': 0.0},
                        {'name': 'status', 'type': 'Enum', 'values': ['pending', 'approved', 'rejected', 'completed']}
                    ],
                    'temporal': True
                }
            },
            'relations': {
                'telecom.owns_account': {'name': '拥有账户', 'source': 'telecom.customer', 'target': 'telecom.account'},
                'telecom.uses_device': {'name': '使用设备', 'source': 'telecom.customer', 'target': 'telecom.device'},
                'telecom.places_order': {'name': '下单', 'source': 'telecom.customer', 'target': 'telecom.order'}
            },
            'functions': {
                'telecom.check_balance': {'name': '余额检查', 'uses_llm': False},
                'telecom.approve_order': {'name': '订单审批', 'uses_llm': True}
            }
        }

    def compile_schema(self):
        return {
            'ddl_sql': '-- Generated DDL\nCREATE TABLE telecom_customer (...);',
            'api_spec': {'endpoints': ['POST /customer', 'GET /customer', 'GET /customer/{id}']},
            'typescript_types': 'export interface Customer { ... }',
            'permission_checks': [],
            'causal_rules': []
        }

    def get_graph_stats(self):
        return {
            'vertex_count': 125,
            'edge_count': 85,
            'class_distribution': {
                'telecom.customer': 5,
                'telecom.account': 5,
                'telecom.device': 5,
                'telecom.order': 4
            }
        }

    def get_vertices(self):
        return [
            {'id': 'c1', 'class': 'telecom.customer', 'label': '客户1', 'attrs': {'name': '张三', 'credit_score': 750}},
            {'id': 'c2', 'class': 'telecom.customer', 'label': '客户2', 'attrs': {'name': '李四', 'credit_score': 680}},
            {'id': 'a1', 'class': 'telecom.account', 'label': '账户1', 'attrs': {'account_type': 'postpaid'}},
        ]

    def get_edges(self):
        return [
            {'source': 'c1', 'target': 'a1', 'relation': 'owns_account'},
            {'source': 'c1', 'target': 'd1', 'relation': 'uses_device'},
        ]

    def execute_graph_query(self):
        return {'results': [], 'execution_time_ms': random.randint(10, 50)}

    def get_temporal_result(self):
        days = 30
        return {
            'data': [{'window': f'{i}天前', 'value': random.randint(1000, 10000), 'count': random.randint(10, 100)} for i in range(days, -1, -1)],
            'total': sum(random.randint(1000, 10000) for _ in range(days)),
            'execution_time_ms': random.randint(100, 500)
        }

    def get_actions(self):
        return [
            {'id': 'telecom.check_balance', 'name': '余额检查', 'uses_llm': False},
            {'id': 'telecom.calculate_charges', 'name': '费用计算', 'uses_llm': False},
            {'id': 'telecom.approve_order', 'name': '订单审批', 'uses_llm': True},
            {'id': 'telecom.risk_alert', 'name': '风险告警', 'uses_llm': False}
        ]

    def execute_action(self):
        return {
            'success': True,
            'output': {'decision': 'approved' if random.random() > 0.3 else 'denied', 'confidence': 0.85},
            'execution_time_ms': random.randint(100, 1000)
        }

    def get_sandboxes(self):
        return [
            {'id': 'sb1', 'name': '测试沙箱1', 'status': 'running', 'created_at': '10:30:00'},
            {'id': 'sb2', 'name': '风险模拟', 'status': 'running', 'created_at': '10:25:00'}
        ]

    def create_sandbox(self):
        return {
            'id': f'sb_{int(time.time())}',
            'name': '新沙箱',
            'status': 'running',
            'created_at': time.strftime('%H:%M:%S'),
            'creation_time_ms': random.randint(200, 500)
        }

    def run_simulation(self):
        return {
            'changed_entities': random.randint(5, 20),
            'triggered_functions': random.randint(1, 10),
            'execution_time_ms': random.randint(500, 2000),
            'status': 'completed'
        }

    def get_causal_events(self):
        return [
            {'id': 1, 'type': 'late_payment', 'desc': '客户逾期付款', 'time': '10:30:15'},
            {'id': 2, 'type': 'risk_increase', 'desc': '风险评分上升', 'time': '10:30:20'},
            {'id': 3, 'type': 'credit_review', 'desc': '触发信用审查', 'time': '10:30:25'},
            {'id': 4, 'type': 'limit_reduction', 'desc': '信用额度降低', 'time': '10:30:30'}
        ]

    def track_causal_chain(self):
        return {
            'chain': [1, 2, 3, 4],
            'depth': 4,
            'root_cause': 1,
            'execution_time_ms': random.randint(50, 200)
        }

    def explain_causal(self):
        return {
            'explanation': '客户首先发生逾期付款事件，导致风险评分上升，触发信用审查，最终导致信用额度降低。',
            'confidence': 0.92
        }

    def get_cubes(self):
        return [
            {'name': 'customer_analysis', 'dimensions': ['region', 'plan_type', 'time'], 'measures': ['revenue', 'count']}
        ]

    def execute_olap_query(self):
        return {
            'data': [
                {'region': '北京', 'revenue': 10110, 'count': 87},
                {'region': '上海', 'revenue': 11655, 'count': 100},
                {'region': '广州', 'revenue': 8934, 'count': 76}
            ],
            'execution_time_ms': random.randint(500, 2000)
        }

def run_server():
    web_dir = os.path.dirname(os.path.abspath(__file__))
    os.chdir(web_dir)
    server = HTTPServer(('0.0.0.0', PORT), AbutionGraphHandler)
    print(f'AbutionGraph Web UI running at http://localhost:{PORT}')
    print('Press Ctrl+C to stop')
    server.serve_forever()

if __name__ == '__main__':
    run_server()
