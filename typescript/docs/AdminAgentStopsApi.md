# AdminAgentStopsApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminAgentStopsKillSwitchTestLast**](#adminagentstopskillswitchtestlast) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test|
|[**adminAgentStopsKillSwitchTestRun**](#adminagentstopskillswitchtestrun) | **POST** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent|
|[**adminAgentStopsList**](#adminagentstopslist) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents|
|[**adminAgentStopsReport**](#adminagentstopsreport) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop|
|[**adminAgentStopsRules**](#adminagentstopsrules) | **GET** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules|
|[**adminAgentStopsRulesUpdate**](#adminagentstopsrulesupdate) | **PUT** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules|

# **adminAgentStopsKillSwitchTestLast**
> AdminAgentStopsKillSwitchTestLastResponse adminAgentStopsKillSwitchTestLast()


### Example

```typescript
import {
    AdminAgentStopsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentStopsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentStopsKillSwitchTestLast(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentStopsKillSwitchTestLastResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The last test, or null when none ran yet |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsKillSwitchTestRun**
> AdminAgentStopsKillSwitchTestRunResponse adminAgentStopsKillSwitchTestRun()

Creates a test agent, issues it a token, suspends it, checks that the token and the agent are refused, and deletes it. No real agent is touched. At most one test per organization per minute.

### Example

```typescript
import {
    AdminAgentStopsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentStopsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentStopsKillSwitchTestRun(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentStopsKillSwitchTestRunResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The test ran. &#x60;passed&#x60; says whether every step held. |  -  |
|**429** | A test ran less than a minute ago. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsList**
> AdminAgentStopsListResponse adminAgentStopsList()

Newest first: every use of the kill switch, every automatic stop and every deletion. Kill switch tests are left out unless an agent id of a test agent is given.

### Example

```typescript
import {
    AdminAgentStopsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentStopsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; //Only the stops of this agent. (optional) (default to undefined)
let limit: number; // (optional) (default to 20)

const { status, data } = await apiInstance.adminAgentStopsList(
    orgId,
    agentId,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] | Only the stops of this agent. | (optional) defaults to undefined|
| **limit** | [**number**] |  | (optional) defaults to 20|


### Return type

**AdminAgentStopsListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Stops |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsReport**
> AdminAgentStopsReportResponse adminAgentStopsReport()

What the stop ended, where it holds already, until when a token that was alive can still be accepted by a resource server that verifies it by itself, what LumoAuth admitted for the agent after the stop (this list should be empty) and what was reported after the stop.

### Example

```typescript
import {
    AdminAgentStopsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentStopsApi(configuration);

let orgId: string; // (default to undefined)
let stopId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentStopsReport(
    orgId,
    stopId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **stopId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentStopsReportResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The containment report |  -  |
|**404** | Unknown stop. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsRules**
> AdminAgentStopsRulesResponse adminAgentStopsRules()

Every rule with its threshold, its response (alert or suspend), the fixed window, the default and the range that the threshold may take.

### Example

```typescript
import {
    AdminAgentStopsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentStopsApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminAgentStopsRules(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentStopsRulesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The rules |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminAgentStopsRulesUpdate**
> AdminAgentStopsRulesResponse adminAgentStopsRulesUpdate(adminAgentStopsRulesUpdateRequest)

Send only the rules to change. A rule that is not named keeps its setting. A threshold outside the rule\'s range is refused, and so is an unknown rule or field value. The change is written to the audit log.

### Example

```typescript
import {
    AdminAgentStopsApi,
    Configuration,
    AdminAgentStopsRulesUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminAgentStopsApi(configuration);

let orgId: string; // (default to undefined)
let adminAgentStopsRulesUpdateRequest: AdminAgentStopsRulesUpdateRequest; //

const { status, data } = await apiInstance.adminAgentStopsRulesUpdate(
    orgId,
    adminAgentStopsRulesUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminAgentStopsRulesUpdateRequest** | **AdminAgentStopsRulesUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminAgentStopsRulesResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The rules after the change |  -  |
|**400** | Unknown rule, a threshold outside the range, or a value of the wrong type. Nothing was changed. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

