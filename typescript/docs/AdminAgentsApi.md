# AdminAgentsApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminAgentLimitsCreate**](#adminagentlimitscreate) | **POST** /orgs/{orgId}/api/v1/admin/agent-limits | Create a limit rule|
|[**adminAgentLimitsDelete**](#adminagentlimitsdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Delete a limit rule|
|[**adminAgentLimitsGet**](#adminagentlimitsget) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Get a limit rule|
|[**adminAgentLimitsList**](#adminagentlimitslist) | **GET** /orgs/{orgId}/api/v1/admin/agent-limits | List limit rules|
|[**adminAgentLimitsUpdate**](#adminagentlimitsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/agent-limits/{limitId} | Change a limit rule|
|[**adminAgentsActivate**](#adminagentsactivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/activate | Activate an agent|
|[**adminAgentsAgentsDisable**](#adminagentsagentsdisable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/disable | Disable agent|
|[**adminAgentsAgentsEnable**](#adminagentsagentsenable) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/enable | Enable agent|
|[**adminAgentsAgentsRotateKey**](#adminagentsagentsrotatekey) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-key | Rotate agent API key|
|[**adminAgentsCreate**](#adminagentscreate) | **POST** /orgs/{orgId}/api/v1/admin/agents | Create a new agent|
|[**adminAgentsDeactivate**](#adminagentsdeactivate) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/deactivate | Deactivate an agent|
|[**adminAgentsDelete**](#adminagentsdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Delete an agent|
|[**adminAgentsGenerateToken**](#adminagentsgeneratetoken) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/token | Generate a token for the agent|
|[**adminAgentsGet**](#adminagentsget) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Get a single agent by ID or agentId|
|[**adminAgentsGetScopes**](#adminagentsgetscopes) | **GET** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Get agent scopes/capabilities|
|[**adminAgentsList**](#adminagentslist) | **GET** /orgs/{orgId}/api/v1/admin/agents | List all agents in the tenant|
|[**adminAgentsReportUsage**](#adminagentsreportusage) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/usage | Report model tokens and cost for an agent|
|[**adminAgentsRevokeKey**](#adminagentsrevokekey) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/revoke-key | Revoke agent API key (nullify it so it can no longer authenticate)|
|[**adminAgentsRotateCredentials**](#adminagentsrotatecredentials) | **POST** /orgs/{orgId}/api/v1/admin/agents/{agentId}/rotate-credentials | Rotate agent credentials|
|[**adminAgentsSetScopes**](#adminagentssetscopes) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId}/scopes | Update agent scopes/capabilities|
|[**patchAdminAgentsUpdate**](#patchadminagentsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent|
|[**putAdminAgentsUpdate**](#putadminagentsupdate) | **PUT** /orgs/{orgId}/api/v1/admin/agents/{agentId} | Update an existing agent|

# **adminAgentLimitsCreate**
> AdminAgentLimitsCreateResponse adminAgentLimitsCreate(adminAgentLimitsCreateRequest)

Creates a rule that limits how often an agent may do an action, how much the amounts may sum up to, or both. The rule applies from the next decision on. Your plan sets how many rules an organization may have.

### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentLimitsCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let adminAgentLimitsCreateRequest: AdminAgentLimitsCreateRequest; //

const { status, data } = await apiInstance.adminAgentLimitsCreate(
    orgId,
    adminAgentLimitsCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentLimitsCreateRequest** | **AdminAgentLimitsCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentLimitsCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | The rule |  -  |
|**400** | invalid_request: a field is missing or malformed; details.field names it |  -  |
|**403** | plan_limit_reached: the plan allows no further rule |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentLimitsDelete**
> MessageResponse adminAgentLimitsDelete()

Deletes the rule and its counters. The action is no longer limited by it from the next decision on.

### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let limitId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentLimitsDelete(
    orgId,
    limitId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **limitId** | [**string**] |  | defaults to undefined|


### Return type

**MessageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Deleted |  -  |
|**404** | Limit rule not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentLimitsGet**
> AdminAgentLimitsCreateResponse adminAgentLimitsGet()

One rule, with what it has counted in the window that is running now.

### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let limitId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentLimitsGet(
    orgId,
    limitId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **limitId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentLimitsCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The rule |  -  |
|**404** | Limit rule not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentLimitsList**
> AdminAgentLimitsListResponse adminAgentLimitsList()

Every limit rule of the organization, oldest first, each with what it has counted in the window that is running now. With agent_id, only the rules written for that agent (rules for every agent are not included).

### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; //Only the rules written for this agent. (optional) (default to undefined)

const { status, data } = await apiInstance.adminAgentLimitsList(
    orgId,
    agentId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] | Only the rules written for this agent. | (optional) defaults to undefined|


### Return type

**AdminAgentLimitsListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The rules |  -  |
|**404** | agent_id names no agent of this organization |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentLimitsUpdate**
> AdminAgentLimitsCreateResponse adminAgentLimitsUpdate(adminAgentLimitsUpdateRequest)

Changes the fields that you send; the others keep their value. A change of action, scope, window, currency or agent starts the count of the rule again, because the earlier count was for another rule. Send \"max_amount\": null or \"max_count\": null to remove one ceiling; a rule keeps at least one.

### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentLimitsUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let limitId: string; // (default to undefined)
let adminAgentLimitsUpdateRequest: AdminAgentLimitsUpdateRequest; //

const { status, data } = await apiInstance.adminAgentLimitsUpdate(
    orgId,
    limitId,
    adminAgentLimitsUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentLimitsUpdateRequest** | **AdminAgentLimitsUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **limitId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentLimitsCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The rule |  -  |
|**400** | invalid_request: a field is malformed; details.field names it |  -  |
|**404** | Limit rule not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsActivate**
> AdminAgentsActivateResponse adminAgentsActivate()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsActivate(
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

**AdminAgentsActivateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent activated. |  -  |
|**400** | The agent holds capabilities that the caller does not hold (switching an agent on needs a caller who could grant all of them), the agent needs a new owner first (its owner was deleted, blocked or switched off: set ownerId with an update), or the agent is revoked. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsAgentsDisable**
> AdminAgentsAgentsDisableResponse adminAgentsAgentsDisable()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsAgentsDisable(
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

**AdminAgentsAgentsDisableResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent disabled. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsAgentsEnable**
> AdminAgentsAgentsEnableResponse adminAgentsAgentsEnable()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsAgentsEnable(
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

**AdminAgentsAgentsEnableResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent enabled. |  -  |
|**400** | The agent holds capabilities that the caller does not hold (switching an agent on needs a caller who could grant all of them), the agent needs a new owner first (its owner was deleted, blocked or switched off: set ownerId with an update), or the agent is revoked. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsAgentsRotateKey**
> AdminAgentsAgentsRotateKeyResponse adminAgentsAgentsRotateKey()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentsAgentsRotateKeyRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let adminAgentsAgentsRotateKeyRequest: AdminAgentsAgentsRotateKeyRequest; //Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). (optional)

const { status, data } = await apiInstance.adminAgentsAgentsRotateKey(
    orgId,
    agentId,
    adminAgentsAgentsRotateKeyRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsAgentsRotateKeyRequest** | **AdminAgentsAgentsRotateKeyRequest**| Optional lifetime of the new API key. Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsAgentsRotateKeyResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | API key rotated. The new key is returned ONCE and cannot be retrieved again. |  -  |
|**400** | The agent does not authenticate with an API key (identity type other than api_key), or the lifetime is invalid. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsCreate**
> AdminAgentsCreateResponse adminAgentsCreate(adminAgentsCreateRequest)


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentsCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let adminAgentsCreateRequest: AdminAgentsCreateRequest; //

const { status, data } = await apiInstance.adminAgentsCreate(
    orgId,
    adminAgentsCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsCreateRequest** | **AdminAgentsCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsCreateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Agent created. The generated credential/secret is returned ONCE and cannot be retrieved again. |  -  |
|**400** | Missing required field: name; an invalid budgetPolicy (unknown key, or a value that is not a number greater than zero); or an ownerId that is not an active account of the organization, or one that holds permissions the caller does not hold. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsDeactivate**
> AdminAgentsDeactivateResponse adminAgentsDeactivate()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsDeactivate(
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

**AdminAgentsDeactivateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent deactivated. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsDelete**
> AdminAgentsDeleteResponse adminAgentsDelete()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsDelete(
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

**AdminAgentsDeleteResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent deleted. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |
|**409** | The agent belongs to a registered agent platform. Revoke it instead; remove the agent platform to remove its agents. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsGenerateToken**
> AdminAgentsGenerateTokenResponse adminAgentsGenerateToken()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentsGenerateTokenRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let adminAgentsGenerateTokenRequest: AdminAgentsGenerateTokenRequest; // (optional)

const { status, data } = await apiInstance.adminAgentsGenerateToken(
    orgId,
    agentId,
    adminAgentsGenerateTokenRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsGenerateTokenRequest** | **AdminAgentsGenerateTokenRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsGenerateTokenResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A generated agent token. The token value is returned ONCE. |  -  |
|**400** | Inactive agent, an agent or MCP server that only takes DPoP-bound tokens when no &#x60;dpopJkt&#x60; was sent (the message names the field), a &#x60;dpopJkt&#x60; that is not a SHA-256 JWK thumbprint, requested scopes outside the agent\&#39;s capabilities, a resource that is not an active MCP server of this organization, or expiresIn above 3600 without a resource. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |
|**429** | budget_exceeded: the agent budget is spent. A token mint counts as one call. Retry-After holds the seconds until the spent window starts again. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsGet**
> AdminAgentsGetResponse adminAgentsGet()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsGet(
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

**AdminAgentsGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The agent record. &#x60;ownerId&#x60; / &#x60;owner&#x60; name the agent\&#39;s owner: the account that created it (for an agent created with an API key, the key\&#39;s creator), or the one that &#x60;ownerId&#x60; named since; null for an agent without an owner. Just-in-time access is asked in the owner\&#39;s name, and the owner cannot review the agent\&#39;s JIT requests. &#x60;createdBy&#x60; is the same account. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsGetScopes**
> AdminAgentsGetScopesResponse adminAgentsGetScopes()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsGetScopes(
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

**AdminAgentsGetScopesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent scopes/capabilities. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsList**
> AdminAgentsListResponse adminAgentsList()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let sortBy: 'name' | 'agentId' | 'status' | 'createdAt' | 'lastUsedAt'; //Sort field. Default: name. Another value is ignored. (optional) (default to undefined)
let sortDir: 'ASC' | 'DESC'; //Sort direction, used with sortBy. (optional) (default to 'ASC')

const { status, data } = await apiInstance.adminAgentsList(
    orgId,
    sortBy,
    sortDir
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **sortBy** | [**&#39;name&#39; | &#39;agentId&#39; | &#39;status&#39; | &#39;createdAt&#39; | &#39;lastUsedAt&#39;**]**Array<&#39;name&#39; &#124; &#39;agentId&#39; &#124; &#39;status&#39; &#124; &#39;createdAt&#39; &#124; &#39;lastUsedAt&#39;>** | Sort field. Default: name. Another value is ignored. | (optional) defaults to undefined|
| **sortDir** | [**&#39;ASC&#39; | &#39;DESC&#39;**]**Array<&#39;ASC&#39; &#124; &#39;DESC&#39;>** | Sort direction, used with sortBy. | (optional) defaults to 'ASC'|


### Return type

**AdminAgentsListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Paginated list of agents. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsReportUsage**
> AdminAgentsReportUsageResponse adminAgentsReportUsage(adminAgentsReportUsageRequest)

For a trusted component of your organization, such as an AI gateway\'s spend callback or an orchestrator, that sees the agent\'s model calls. Adds the tokens and cost to the agent\'s budget windows (current UTC hour, day and month), exactly like POST /agents/me/usage from the agent itself. The report adds no API call and is accepted even when the budget is spent.

### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentsReportUsageRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let adminAgentsReportUsageRequest: AdminAgentsReportUsageRequest; //

const { status, data } = await apiInstance.adminAgentsReportUsage(
    orgId,
    agentId,
    adminAgentsReportUsageRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsReportUsageRequest** | **AdminAgentsReportUsageRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsReportUsageResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Recorded. |  -  |
|**400** | tokens or cost_usd is missing, negative, too large or not a number. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsRevokeKey**
> AdminAgentsRevokeKeyResponse adminAgentsRevokeKey()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentsRevokeKey(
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

**AdminAgentsRevokeKeyResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent API key revoked (nullified). |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsRotateCredentials**
> AdminAgentsRotateCredentialsResponse adminAgentsRotateCredentials()


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentsAgentsRotateKeyRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let adminAgentsAgentsRotateKeyRequest: AdminAgentsAgentsRotateKeyRequest; //For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). (optional)

const { status, data } = await apiInstance.adminAgentsRotateCredentials(
    orgId,
    agentId,
    adminAgentsAgentsRotateKeyRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsAgentsRotateKeyRequest** | **AdminAgentsAgentsRotateKeyRequest**| For an api_key agent, the optional lifetime of the new key (ignored for a client secret). Without either field the current expiry date is kept, unless it has already passed (then the new key gets 180 days). | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsRotateCredentialsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Credentials rotated. The new secret is returned ONCE and cannot be retrieved again. |  -  |
|**400** | Credentials cannot be rotated for this agent (invalid identity type). |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentsSetScopes**
> AdminAgentsSetScopesResponse adminAgentsSetScopes(adminAgentsSetScopesRequest)


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    AdminAgentsSetScopesRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let adminAgentsSetScopesRequest: AdminAgentsSetScopesRequest; //

const { status, data } = await apiInstance.adminAgentsSetScopes(
    orgId,
    agentId,
    adminAgentsSetScopesRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentsSetScopesRequest** | **AdminAgentsSetScopesRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentsSetScopesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent scopes updated. |  -  |
|**400** | scopes array is required. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminAgentsUpdate**
> PutAdminAgentsUpdateResponse patchAdminAgentsUpdate(putAdminAgentsUpdateRequest)


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    PutAdminAgentsUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let putAdminAgentsUpdateRequest: PutAdminAgentsUpdateRequest; //

const { status, data } = await apiInstance.patchAdminAgentsUpdate(
    orgId,
    agentId,
    putAdminAgentsUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAdminAgentsUpdateRequest** | **PutAdminAgentsUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**PutAdminAgentsUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent updated. |  -  |
|**400** | Invalid budgetPolicy (an unknown key, or a value that is not a number greater than zero); canActOnBehalfOfUsers that is not true or false; when switching delegation on, an editor who does not hold every capability of the agent; an ownerId that is not an active account of the organization, or one that holds permissions the caller does not hold; or status active for an agent that needs a new owner. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminAgentsUpdate**
> PutAdminAgentsUpdateResponse putAdminAgentsUpdate(putAdminAgentsUpdateRequest)


### Example

```typescript
import {
    AdminAgentsApi,
    Configuration,
    PutAdminAgentsUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (default to undefined)
let putAdminAgentsUpdateRequest: PutAdminAgentsUpdateRequest; //

const { status, data } = await apiInstance.putAdminAgentsUpdate(
    orgId,
    agentId,
    putAdminAgentsUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **putAdminAgentsUpdateRequest** | **PutAdminAgentsUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | defaults to undefined|


### Return type

**PutAdminAgentsUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Agent updated. |  -  |
|**400** | Invalid budgetPolicy (an unknown key, or a value that is not a number greater than zero); canActOnBehalfOfUsers that is not true or false; when switching delegation on, an editor who does not hold every capability of the agent; an ownerId that is not an active account of the organization, or one that holds permissions the caller does not hold; or status active for an agent that needs a new owner. |  -  |
|**401** | Authentication required. |  -  |
|**403** | Admin privileges required. |  -  |
|**404** | Organization or agent not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

