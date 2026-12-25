# JitApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**approveRequest**](#approverequest) | **POST** /orgs/{orgId}/api/v1/jit/approve/{requestId} | HITL: Approve a pending JIT request (requires user auth).|
|[**completeTask**](#completetask) | **POST** /orgs/{orgId}/api/v1/jit/task/{taskId}/complete | Complete a task and cleanup resources.|
|[**createTask**](#createtask) | **POST** /orgs/{orgId}/api/v1/jit/task | Create a new ephemeral task/persona for an agent.|
|[**denyRequest**](#denyrequest) | **POST** /orgs/{orgId}/api/v1/jit/deny/{requestId} | HITL: Deny a pending JIT request (requires user auth).|
|[**evaluateTask**](#evaluatetask) | **POST** /orgs/{orgId}/api/v1/jit/task/{taskId}/evaluate | CAEP: Trigger continuous access evaluation for a task.|
|[**getRequestStatus**](#getrequeststatus) | **GET** /orgs/{orgId}/api/v1/jit/request/{requestId}/status | Get the status of a JIT permission request.|
|[**getRequestToken**](#getrequesttoken) | **POST** /orgs/{orgId}/api/v1/jit/request/{requestId}/token | Exchange an approved JIT request for a downscoped token.|
|[**jitPendingRequest**](#jitpendingrequest) | **GET** /orgs/{orgId}/api/v1/jit/pending/{requestId} | One pending request of the review inbox|
|[**jitRedeem**](#jitredeem) | **POST** /orgs/{orgId}/api/v1/jit/redeem | Spend one use of a just-in-time grant, for one exact call.|
|[**listPendingRequests**](#listpendingrequests) | **GET** /orgs/{orgId}/api/v1/jit/pending | Get pending HITL requests for the tenant.|
|[**requestPermission**](#requestpermission) | **POST** /orgs/{orgId}/api/v1/jit/request | Request a JIT permission using RFC 9396 authorization_details.|

# **approveRequest**
> ApproveRequestResponse approveRequest()


### Example

```typescript
import {
    JitApi,
    Configuration,
    ApproveRequestRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let requestId: string; // (default to undefined)
let approveRequestRequest: ApproveRequestRequest; // (optional)

const { status, data } = await apiInstance.approveRequest(
    orgId,
    requestId,
    approveRequestRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **approveRequestRequest** | **ApproveRequestRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **requestId** | [**string**] |  | defaults to undefined|


### Return type

**ApproveRequestResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Request approved. |  -  |
|**400** | Invalid request (e.g. request not in an approvable state). |  -  |
|**401** | Authentication required. |  -  |
|**403** | The caller belongs to another organization, lacks jit.approve, or may not act on the agent. |  -  |
|**404** | Organization or request not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **completeTask**
> CompleteTaskResponse completeTask()


### Example

```typescript
import {
    JitApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let taskId: string; // (default to undefined)

const { status, data } = await apiInstance.completeTask(
    orgId,
    taskId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **taskId** | [**string**] |  | defaults to undefined|


### Return type

**CompleteTaskResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Task completed and resources cleaned up. |  -  |
|**401** | Invalid or missing agent token. |  -  |
|**403** | Task belongs to a different agent, or a JIT token of another task was used. |  -  |
|**404** | Organization or task not found. |  -  |
|**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createTask**
> CreateTaskResponse createTask()

Each task gets a unique sub-identity with isolated permissions. This limits the \"blast radius\" of any potential compromise.  Request body: {   \"name\": \"Research Task #123\",           // Optional: human-readable name   \"type\": \"research\",                     // Optional: task type for categorization   \"parent_task_id\": \"task_abc123\",        // Optional: an open task of this organization that the new task is a step of   \"on_behalf_of\": \"user@example.com\"      // Optional: delegation context }

### Example

```typescript
import {
    JitApi,
    Configuration,
    CreateTaskRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let createTaskRequest: CreateTaskRequest; // (optional)

const { status, data } = await apiInstance.createTask(
    orgId,
    createTaskRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **createTaskRequest** | **CreateTaskRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**CreateTaskResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Ephemeral task/persona created. |  -  |
|**400** | Delegation user not found or not authorized, or parent_task_id does not name an open task of this organization, or the chain of tasks is already 5 tasks deep. |  -  |
|**401** | Invalid or missing agent token. |  -  |
|**403** | Agent is not authorized to act on behalf of users. |  -  |
|**404** | Organization not found. |  -  |
|**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **denyRequest**
> DenyRequestResponse denyRequest()


### Example

```typescript
import {
    JitApi,
    Configuration,
    DenyRequestRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let requestId: string; // (default to undefined)
let denyRequestRequest: DenyRequestRequest; // (optional)

const { status, data } = await apiInstance.denyRequest(
    orgId,
    requestId,
    denyRequestRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **denyRequestRequest** | **DenyRequestRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|
| **requestId** | [**string**] |  | defaults to undefined|


### Return type

**DenyRequestResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Request denied. |  -  |
|**400** | Invalid request (e.g. request not in a deniable state). |  -  |
|**401** | Authentication required. |  -  |
|**403** | The caller belongs to another organization, lacks jit.approve, or may not act on the agent. |  -  |
|**404** | Organization or request not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **evaluateTask**
> object evaluateTask()


### Example

```typescript
import {
    JitApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let taskId: string; // (default to undefined)

const { status, data } = await apiInstance.evaluateTask(
    orgId,
    taskId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **taskId** | [**string**] |  | defaults to undefined|


### Return type

**object**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Continuous access evaluation (CAEP) result for the task. |  -  |
|**401** | Authentication required. Agent, JIT and delegated credentials are not accepted. |  -  |
|**403** | The caller is not a user of this organization with the &#x60;jit.approve&#x60; permission, or the access token lacks the &#x60;jit:approve&#x60; scope. |  -  |
|**404** | Organization or task not found. |  -  |
|**415** | A session caller must send Content-Type: application/json or an X-CSRF-Token / X-Requested-With header. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getRequestStatus**
> GetRequestStatusResponse getRequestStatus()

Agents poll this endpoint while waiting for HITL approval.

### Example

```typescript
import {
    JitApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let requestId: string; // (default to undefined)

const { status, data } = await apiInstance.getRequestStatus(
    orgId,
    requestId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **requestId** | [**string**] |  | defaults to undefined|


### Return type

**GetRequestStatusResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Current status of the JIT permission request. |  -  |
|**401** | Invalid or missing agent token. |  -  |
|**403** | Request belongs to a different agent, or a JIT token of another task was used. |  -  |
|**404** | Organization or request not found. |  -  |
|**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getRequestToken**
> GetRequestTokenResponse getRequestToken()

Implements RFC 8693 Token Exchange with RFC 9396 authorization_details.

### Example

```typescript
import {
    JitApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let requestId: string; // (default to undefined)

const { status, data } = await apiInstance.getRequestToken(
    orgId,
    requestId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **requestId** | [**string**] |  | defaults to undefined|


### Return type

**GetRequestTokenResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A downscoped JIT token (RFC 8693 token exchange). |  -  |
|**401** | Invalid or missing agent token. |  -  |
|**403** | &#x60;access_denied&#x60;: the request was denied (with &#x60;status&#x60; &#x60;denied&#x60; and the reviewer\&#39;s &#x60;agent_message&#x60;), belongs to another agent, or the token acts for another user. &#x60;authorization_pending&#x60;: the request still waits; the only code to poll on. &#x60;request_not_redeemable&#x60;: final (expired, already exchanged, task ended, agent or organization inactive; see &#x60;status&#x60;). &#x60;jit_principal_not_allowed&#x60;: a JIT token was used. |  -  |
|**404** | Organization or request not found. |  -  |
|**429** | rate_limit_exceeded, or budget_exceeded when the agent budget is spent (Retry-After holds the seconds until the spent window starts again). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **jitPendingRequest**
> JitPendingRequestResponse jitPendingRequest()

Returns one request that waits for a decision, in the shape of a row of GET /jit/pending. For a reviewer (`jit.approve`), and for the user whose own consent the request waits for. `can_decide` says whether the caller\'s approve or deny would be accepted, and `reason` why not.

### Example

```typescript
import {
    JitApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let requestId: string; // (default to undefined)

const { status, data } = await apiInstance.jitPendingRequest(
    orgId,
    requestId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **requestId** | [**string**] |  | defaults to undefined|


### Return type

**JitPendingRequestResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The pending request. |  -  |
|**401** | Authentication required. |  -  |
|**403** | The caller belongs to another organization, lacks jit.approve (and the request does not wait for their consent), or is outside the audience of the agent. |  -  |
|**404** | Organization or request not found. |  -  |
|**410** | request_not_pending: the request was decided, cancelled or has expired. &#x60;status&#x60; names its state. |  -  |
|**429** | Too many review calls. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **jitRedeem**
> JitRedeemResponse jitRedeem()

The enforcement point (an MCP server, a proxy, an SDK adapter, your API) calls this BEFORE it runs the call, and runs the call only when the answer is 200 with `redeemed: true`.

### Example

```typescript
import {
    JitApi,
    Configuration,
    JitRedeemRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let jitRedeemRequest: JitRedeemRequest; // (optional)

const { status, data } = await apiInstance.jitRedeem(
    orgId,
    jitRedeemRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **jitRedeemRequest** | **JitRedeemRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**JitRedeemResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The use is spent. Run the call. |  -  |
|**400** | Do not run the call. &#x60;invalid_request&#x60; (malformed JSON or member, see &#x60;field&#x60;), &#x60;call_required&#x60; (the grant is bound to a call and no digest was sent) or &#x60;amount_required&#x60;. The body carries &#x60;redeemed: false&#x60;. |  -  |
|**401** | Invalid or missing token. |  -  |
|**409** | Do not run the call. &#x60;call_mismatch&#x60; (the digest is not the approved one), &#x60;amount_mismatch&#x60; (above the approved amount or another currency) or &#x60;grant_used&#x60; (every use is spent). The body carries &#x60;redeemed: false&#x60;. |  -  |
|**410** | Do not run the call. &#x60;grant_not_active&#x60;: the grant expired, was revoked, or its task has ended. |  -  |
|**429** | Do not run the call. &#x60;limit_exceeded&#x60; (a limit rule of the organization, with &#x60;limit&#x60; and &#x60;Retry-After&#x60;) or &#x60;rate_limit_exceeded&#x60;. |  -  |
|**503** | Do not run the call. The redemption could not be recorded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listPendingRequests**
> ListPendingRequestsResponse listPendingRequests()


### Example

```typescript
import {
    JitApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.listPendingRequests(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**ListPendingRequestsResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Pending HITL requests the caller may see. Each row carries &#x60;can_decide&#x60; (whether the caller\&#39;s approve or deny would be accepted now) and &#x60;reason&#x60; (why not: &#x60;agent_owner&#x60;, &#x60;on_own_behalf&#x60;, &#x60;outside_agent_audience&#x60;, &#x60;account_inactive&#x60;, &#x60;missing_permission&#x60;; null when &#x60;can_decide&#x60; is true) with &#x60;reason_description&#x60;. |  -  |
|**401** | Authentication required. |  -  |
|**403** | The caller belongs to another organization or lacks jit.approve. |  -  |
|**404** | Organization not found. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **requestPermission**
> RequestPermissionResponse requestPermission(requestPermissionRequest)

Request body: {   \"task_id\": \"task_abc123\",                     // Required: task context   \"authorization_details\": {                    // Required: RFC 9396 object     \"type\": \"file_access\",     \"actions\": [\"read\"],     \"identifier\": \"report_2024.pdf\"   },   \"justification\": \"Need to analyze Q4 data\",   // Optional: human-readable   \"requested_ttl\": 300,                         // Optional: 5-15 minutes (default 10)   \"callback_url\": \"https://...\"                 // Optional: HITL notification webhook }  Response: - For low-risk: Immediate approval + ability to get token - For high-risk: Returns pending status, triggers HITL workflow

### Example

```typescript
import {
    JitApi,
    Configuration,
    RequestPermissionRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new JitApi(configuration);

let orgId: string; // (default to undefined)
let requestPermissionRequest: RequestPermissionRequest; //

const { status, data } = await apiInstance.requestPermission(
    orgId,
    requestPermissionRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **requestPermissionRequest** | **RequestPermissionRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**RequestPermissionResponse**

### Authorization

[BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | Permission request created (auto-approved for low risk, otherwise pending HITL). |  -  |
|**400** | Missing/invalid task_id, authorization_details, or the task is not active. |  -  |
|**401** | Invalid or missing agent token. |  -  |
|**403** | Task belongs to a different agent, or task_suspended: continuous access evaluation suspended the task on this request. |  -  |
|**404** | Organization or task not found. |  -  |
|**429** | Rate limit exceeded. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

