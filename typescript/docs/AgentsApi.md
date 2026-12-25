# AgentsApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**actionRecordKeys**](#actionrecordkeys) | **GET** /orgs/{orgId}/api/v1/.well-known/action-record-keys.json | Public keys of the signed action records|
|[**agentApprovalRedeem**](#agentapprovalredeem) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/redeem | Spend one use of an approved action, for one exact call.|
|[**agentsMeToolCalls**](#agentsmetoolcalls) | **POST** /orgs/{orgId}/api/v1/agents/me/tool-calls | Report the tool calls that the agent\&#39;s host gated|
|[**ask**](#ask) | **POST** /orgs/{orgId}/api/v1/agents/ask | Agent-friendly permission check (Natural Language style)|
|[**attest**](#attest) | **POST** /orgs/{orgId}/api/v1/agents/{agentId}/attest | Workload attestation: exchange a cloud OIDC token for an agent access token|
|[**authorizeMcp**](#authorizemcp) | **POST** /orgs/{orgId}/api/v1/agents/me/mcp/authorize | Per-MCP-tool authorization for the authenticated agent (dx B3).|
|[**createApproval**](#createapproval) | **POST** /orgs/{orgId}/api/v1/agents/me/approvals | |
|[**getAgentCard**](#getagentcard) | **GET** /orgs/{orgId}/api/v1/agents/{agentId}/agent-card | Signed A2A agent card|
|[**getApprovalStatus**](#getapprovalstatus) | **GET** /orgs/{orgId}/api/v1/agents/me/approvals/{token}/status | |
|[**getCurrentAgent**](#getcurrentagent) | **GET** /orgs/{orgId}/api/v1/agents/me | Get details about the currently authenticated agent|
|[**pollAgentEnrollment**](#pollagentenrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments/token | Poll an agent enrollment (no credential)|
|[**registerAgent**](#registeragent) | **POST** /orgs/{orgId}/api/v1/agents/register | Register (or re-register) an agent|
|[**reportAgentUsage**](#reportagentusage) | **POST** /orgs/{orgId}/api/v1/agents/me/usage | Report the model tokens and cost that the agent used|
|[**startAgentEnrollment**](#startagentenrollment) | **POST** /orgs/{orgId}/api/v1/agents/enrollments | Start an agent enrollment (no credential)|
|[**verifyAgentCard**](#verifyagentcard) | **POST** /orgs/{orgId}/api/v1/agents/agent-card/verify | Verify a signed A2A agent card|

# **actionRecordKeys**
> ActionRecordKeysResponse actionRecordKeys()

Every key that signed an action record of the organization, as a JWK Set. A rotated, revoked or removed key stays listed, so that older records keep verifying; `lumo_key_status` gives its state. Public and cacheable (Cache-Control: public, max-age=3600). Do not use this document to verify tokens.

### Example

```typescript
import {
    AgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.actionRecordKeys(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**ActionRecordKeysResponse**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | JWK Set |  -  |
|**404** | invalid_tenant: unknown or inactive organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **agentApprovalRedeem**
> AgentApprovalRedeemResponse agentApprovalRedeem()

The agent\'s enforcement code calls this BEFORE it runs the approved call, and runs the call only when the answer is 200 with `redeemed: true`. An approval says yes once (or `max_uses` times), within ten minutes of the decision.

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    AgentApprovalRedeemRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let token: string; // (default to undefined)
let agentApprovalRedeemRequest: AgentApprovalRedeemRequest; // (optional)

const { status, data } = await apiInstance.agentApprovalRedeem(
    orgId,
    token,
    agentApprovalRedeemRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **agentApprovalRedeemRequest** | **AgentApprovalRedeemRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **token** | [**string**] |  | defaults to undefined|


### Return type

**AgentApprovalRedeemResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The use is spent. Run the call. |  -  |
|**400** | Do not run the call. &#x60;invalid_request&#x60; (see &#x60;field&#x60;), &#x60;call_required&#x60; or &#x60;amount_required&#x60;. The body carries &#x60;redeemed: false&#x60;. |  -  |
|**403** | Caller is not an agent, the request belongs to another agent, or the token is a test token or scope-narrowed. |  -  |
|**404** | Organization or approval request not found. |  -  |
|**409** | Do not run the call. &#x60;not_approved&#x60;, &#x60;call_mismatch&#x60;, &#x60;amount_mismatch&#x60; or &#x60;grant_used&#x60;. |  -  |
|**410** | Do not run the call. &#x60;grant_not_active&#x60;: more than ten minutes passed since the decision. |  -  |
|**429** | Do not run the call. &#x60;limit_exceeded&#x60; (a limit rule, with &#x60;limit&#x60; and &#x60;Retry-After&#x60;) or &#x60;rate_limited&#x60;. |  -  |
|**503** | Do not run the call. The redemption could not be recorded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **agentsMeToolCalls**
> AgentsMeToolCallsResponse agentsMeToolCalls(agentsMeToolCallsRequest)

Records each call as an agent.tool_call.reported audit entry and as one signed action record of kind report, both marked as reported by the agent. Send what the host knows after a call: the tool, how the gate decided (allowed or denied by LumoAuth, approved, refused or expired by a person, blocked by the host\'s own rules) and the outcome. Never send arguments or results: arguments_sha256 identifies the arguments, and an unknown field is refused. Up to 50 calls per report. Agent credentials only; portal test tokens and scope-narrowed tokens are refused. Rate limited per agent.

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    AgentsMeToolCallsRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentsMeToolCallsRequest: AgentsMeToolCallsRequest; //

const { status, data } = await apiInstance.agentsMeToolCalls(
    orgId,
    agentsMeToolCallsRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **agentsMeToolCallsRequest** | **AgentsMeToolCallsRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AgentsMeToolCallsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Recorded. |  -  |
|**400** | invalid_request: calls is missing, empty or longer than 50, or a call has an unknown field or an invalid value (the description names it). |  -  |
|**403** | test_token_not_accepted, cross_tenant or insufficient_scope (the token was narrowed with a scope). |  -  |
|**429** | rate_limited: too many reports from this agent. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **ask**
> AskResponse ask(askRequest)

POST /orgs/{orgId}/api/v1/agents/ask Body: {   \"action\": \"document:read\",   \"context\": {\"id\": \"123\"} }

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    AskRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let askRequest: AskRequest; //

const { status, data } = await apiInstance.ask(
    orgId,
    askRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **askRequest** | **AskRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AskResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Authorization decision for the requested action. |  -  |
|**400** | Missing required field: action; invalid_request: audit is not denials or always, or arguments_digest is not sha256: and 64 hexadecimal characters; or invalid_action: an agent wrote the action in the dot form (invoices.read). Agents write &lt;resource&gt;:&lt;action&gt; (invoices:read); a user\&#39;s action is a permission slug. |  -  |
|**403** | plan_limit_reached: the Ask API calls that the plan includes for this month are used (plans without overage only). |  -  |
|**429** | budget_exceeded: the agent budget is spent. Retry-After holds the seconds until the spent window starts again. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **attest**
> AttestResponse attest(attestRequest)

Public (the attestation token is the credential). The agent runtime presents a cloud-issued OIDC token (GitHub Actions, GCP, AWS IRSA, Kubernetes, Azure, SPIFFE, …); its signature is verified against the issuer JWKS and its subject against the agent\'s registered workload identity binding. Rate limited per IP and per agent; every rejection is the same generic 401.

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    AttestRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let attestRequest: AttestRequest; //

const { status, data } = await apiInstance.attest(
    orgId,
    agentId,
    attestRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **attestRequest** | **AttestRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**AttestResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Attestation accepted: a short-lived (15 minute) LumoAuth access token scoped to the agent\&#39;s capabilities, or to the subset named by the optional &#x60;scope&#x60; field of the request body. Sent with a &#x60;DPoP&#x60; header, the token is DPoP-bound (token_type DPoP, cnf.jkt). |  -  |
|**400** | invalid_json, missing_attestation_token, invalid_scope, invalid_dpop_proof, or use_dpop_nonce with a DPoP-Nonce header when the organization requires server nonces. The nonce challenge comes before the attestation token is checked (it stays unspent) and before the budget is charged: resend the same request with a proof that carries the nonce. |  * DPoP-Nonce - Fresh server nonce when the request carried a DPoP proof (RFC 9449 §8). <br>  |
|**401** | attestation_rejected — generic for unknown agent, inactive agent / organization, or a token that failed verification. |  -  |
|**403** | access_policy_denied — a conditional access policy refused the agent (reason code included). |  -  |
|**404** | tenant_not_found. |  -  |
|**429** | rate_limit_exceeded (Retry-After: 60), or budget_exceeded: the agent\&#39;s budget is spent (Retry-After: seconds until the spent window ends). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **authorizeMcp**
> AuthorizeMcpResponse authorizeMcp(authorizeMcpRequest)

An AGENT asks about itself: \"may I invoke <server>/<tool>?\" — with its own credential, before it calls the tool. Zanzibar-backed allow/deny (tool-level or server-wide grant), audited either way.  An MCP SERVER must not use this endpoint: it would have to forward the agent\'s token (MCP 2026-07-28 forbids token passthrough). Servers call POST /orgs/{orgId}/api/v1/mcp/servers/{serverId}/tools/authorize with their own client-credentials token instead ({@see \\McpAuthorizationController::authorizeTool()}).  POST /orgs/{orgId}/api/v1/agents/me/mcp/authorize Body: { \"server_id\": \"mcp_0123…\", \"tool\": \"send_payment_reminder\" }

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    AuthorizeMcpRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let authorizeMcpRequest: AuthorizeMcpRequest; //

const { status, data } = await apiInstance.authorizeMcp(
    orgId,
    authorizeMcpRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **authorizeMcpRequest** | **AuthorizeMcpRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AuthorizeMcpResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Allowed — the agent may invoke the tool. |  -  |
|**403** | Denied — no matching per-tool or server-wide grant. |  -  |
|**400** | server_id and tool are required, or contain forbidden characters, or are too long together. |  -  |
|**404** | unknown_server — server_id is not an active MCP server of this organization. |  -  |
|**429** | budget_exceeded: the agent budget is spent. Retry-After holds the seconds until the spent window starts again. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createApproval**
> CreateApprovalResponse createApproval(createApprovalRequest)


### Example

```typescript
import {
    AgentsApi,
    Configuration,
    CreateApprovalRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let createApprovalRequest: CreateApprovalRequest; //

const { status, data } = await apiInstance.createApproval(
    orgId,
    createApprovalRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **createApprovalRequest** | **CreateApprovalRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**CreateApprovalResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Approval request created and delivered (see &#x60;delivery&#x60;). |  -  |
|**202** | User has no push device; an email sign-in fallback link was sent. |  -  |
|**400** | Invalid JSON, task_id, reason, impact, expires_in, meta (invalid_meta names the field) or authorization_details (invalid_authorization_details names the field), or on_behalf_of_required: on_behalf_of was left out and the agent has no owner. |  -  |
|**403** | Caller is not an agent, belongs to another organization, presents a scope-narrowed token (insufficient_scope), lacks delegation permission for a named user (delegation_not_permitted), or plan_limit_reached: the agent approvals that the plan includes for this month are used. |  -  |
|**409** | owner_unavailable: on_behalf_of was left out and the owner\&#39;s account cannot answer (deactivated, blocked or deleted). |  -  |
|**404** | Organization or target user not found. |  -  |
|**428** | User has no enrolled push device, no approval channel receives the request, and the email fallback could not be sent. |  -  |
|**429** | Rate limited (per organization, agent and user); &#x60;limit_exceeded&#x60;: a limit rule of the organization refuses the action (with &#x60;limit&#x60; and &#x60;Retry-After&#x60;); &#x60;too_many_pending_approvals&#x60;: too many requests of this agent, or for this person, already wait for an answer. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getAgentCard**
> SignedAgentCard getAgentCard()

Public. Returns the JWS-signed A2A AgentCard of an active agent that has published an A2A endpoint. Cacheable (Cache-Control: public, max-age=300).

### Example

```typescript
import {
    AgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.getAgentCard(
    orgId,
    agentId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**SignedAgentCard**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The A2A AgentCard with a detached JWS signature over its JCS-canonical content (signatures[].protected + signature, verifiable against this organization\&#39;s JWKS). |  -  |
|**404** | not_found — unknown organization, or the agent is unknown, inactive or has no published A2A card. |  -  |
|**429** | rate_limited — too many card requests from this address (Retry-After). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getApprovalStatus**
> GetApprovalStatusResponse getApprovalStatus()


### Example

```typescript
import {
    AgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let token: string; // (default to undefined)

const { status, data } = await apiInstance.getApprovalStatus(
    orgId,
    token
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **token** | [**string**] |  | defaults to undefined|


### Return type

**GetApprovalStatusResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Current status of the approval request. |  -  |
|**403** | Caller is not an agent, or the request belongs to another agent. |  -  |
|**404** | Organization or approval request not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getCurrentAgent**
> GetCurrentAgentResponse getCurrentAgent()

GET /orgs/{orgId}/api/v1/agents/me

### Example

```typescript
import {
    AgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.getCurrentAgent(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**GetCurrentAgentResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Identity, capabilities, and workspace of the authenticated principal. |  -  |
|**401** | Unauthorized — no authenticated principal. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **pollAgentEnrollment**
> PollAgentEnrollmentResponse pollAgentEnrollment(pollAgentEnrollmentRequest)

Polled by the setup command with its enrollment code, no faster than the interval (RFC 8628 §3.4 style). While nobody has decided: 400 authorization_pending; polled too fast: 400 slow_down (and the interval grows by 5 seconds); refused: 400 access_denied; after expiry, for an unknown code, or once the result was delivered: 400 expired_token. Approved: 200 with the agent id, once. The enrollment code is not a credential of the agent: the result names the agent, the private key that authenticates it never leaves the machine.

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    PollAgentEnrollmentRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let pollAgentEnrollmentRequest: PollAgentEnrollmentRequest; //

const { status, data } = await apiInstance.pollAgentEnrollment(
    orgId,
    pollAgentEnrollmentRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **pollAgentEnrollmentRequest** | **PollAgentEnrollmentRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**PollAgentEnrollmentResponse**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Approved. Delivered once; later polls answer expired_token. |  -  |
|**400** | authorization_pending, slow_down, access_denied, expired_token or invalid_request. |  -  |
|**404** | Unknown organization. |  -  |
|**429** | too_many_requests: too many polls from this address (Retry-After). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **registerAgent**
> RegisterAgentResponse registerAgent(registerAgentRequest)


### Example

```typescript
import {
    AgentsApi,
    Configuration,
    RegisterAgentRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let registerAgentRequest: RegisterAgentRequest; //

const { status, data } = await apiInstance.registerAgent(
    orgId,
    registerAgentRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **registerAgentRequest** | **RegisterAgentRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**RegisterAgentResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Registered agent |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **reportAgentUsage**
> ReportAgentUsageResponse reportAgentUsage(adminAgentsReportUsageRequest)

Adds the reported tokens and cost to the agent\'s budget windows (current UTC hour, day and month). LumoAuth does not see model calls, so token and cost limits apply only to usage that is reported here or through the Admin API. The report adds no API call and is accepted even when the budget is spent. Agent credentials only; portal test tokens are refused. Rate limited per agent.

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    AdminAgentsReportUsageRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let adminAgentsReportUsageRequest: AdminAgentsReportUsageRequest; //

const { status, data } = await apiInstance.reportAgentUsage(
    orgId,
    adminAgentsReportUsageRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsReportUsageRequest** | **AdminAgentsReportUsageRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**ReportAgentUsageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Recorded. &#x60;budget&#x60; has the same shape as &#x60;budget_policy&#x60; in UserInfo; &#x60;exhausted: true&#x60; means that the next metered call gets 429. |  -  |
|**400** | invalid_request: tokens or cost_usd is missing, negative, too large or not a number. |  -  |
|**403** | test_token_not_accepted, cross_tenant or insufficient_scope (the token was narrowed with a scope). |  -  |
|**429** | rate_limited: too many reports from this agent. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **startAgentEnrollment**
> StartAgentEnrollmentResponse startAgentEnrollment(startAgentEnrollmentRequest)

The setup command of a personal agent sends its public key and the capabilities it asks for, and gets a user code to show its owner. A signed-in person with permission to create agents opens verification_uri, types the code, checks the key fingerprint against the one in the terminal, adjusts the checklist and approves; the machine then polls the token endpoint of the enrollment for the agent id. No credential is sent or needed. Text is cleaned like any untrusted text; exactly one public key is accepted. The risk, label and checked members of a capability are the machine\'s own description: the approval page shows the scope itself, grades it from the scope, and pre-ticks only capabilities that it reads as plain reads. Rate limited per client address and per organization. An organization holds at most 20 waiting requests and one client address at most 3; when a queue is full, a new request replaces a waiting one that nobody has opened on the approval page, and that one then answers expired_token.

### Example

```typescript
import {
    AgentsApi,
    Configuration,
    StartAgentEnrollmentRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let startAgentEnrollmentRequest: StartAgentEnrollmentRequest; //

const { status, data } = await apiInstance.startAgentEnrollment(
    orgId,
    startAgentEnrollmentRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **startAgentEnrollmentRequest** | **StartAgentEnrollmentRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**StartAgentEnrollmentResponse**

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Enrollment started. Show user_code, verification_uri and key_fingerprint to the person; keep enrollment_code secret and poll with it. |  -  |
|**400** | invalid_request; error_description names the field. |  -  |
|**404** | Unknown organization. |  -  |
|**429** | too_many_requests: rate limited, or every waiting request that could give way is open on the approval page (Retry-After). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **verifyAgentCard**
> VerifyAgentCardResponse verifyAgentCard(requestBody)

Authenticated (user, agent or API key of this organization). The body is the signed card itself, or {\"card\": {...}, \"jwks_uri\": \"https://...\"} to verify against an external issuer\'s key set (SSRF-guarded); by default the organization\'s own JWKS is used.

### Example

```typescript
import {
    AgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AgentsApi(configuration);

let orgId: string; // (default to undefined)
let requestBody: { [key: string]: any; }; //

const { status, data } = await apiInstance.verifyAgentCard(
    orgId,
    requestBody
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **requestBody** | **{ [key: string]: any; }**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**VerifyAgentCardResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Verification result — 200 for both outcomes. valid&#x3D;true carries signer and card_summary; valid&#x3D;false carries error. |  -  |
|**400** | invalid_request — body is not a JSON agent card. |  -  |
|**403** | Caller does not belong to this organization. |  -  |
|**404** | Unknown organization. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

