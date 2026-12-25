# AdminLumoTetherApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminTetherDevicesApprove**](#admintetherdevicesapprove) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device|
|[**adminTetherDevicesGet**](#admintetherdevicesget) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device|
|[**adminTetherDevicesInventory**](#admintetherdevicesinventory) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device|
|[**adminTetherDevicesInventoryChanges**](#admintetherdevicesinventorychanges) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device|
|[**adminTetherDevicesList**](#admintetherdeviceslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices|
|[**adminTetherDevicesRevoke**](#admintetherdevicesrevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device|
|[**adminTetherEventsList**](#admintethereventslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events|
|[**adminTetherEventsListContent**](#admintethereventslistcontent) | **GET** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content|
|[**adminTetherPolicyGet**](#admintetherpolicyget) | **GET** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy|
|[**adminTetherPolicyUpdate**](#admintetherpolicyupdate) | **PUT** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy|
|[**adminTetherRulesGet**](#admintetherrulesget) | **GET** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules|
|[**adminTetherRulesReplace**](#admintetherrulesreplace) | **PUT** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules|
|[**adminTetherSessionsEvents**](#admintethersessionsevents) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session|
|[**adminTetherSessionsEventsContent**](#admintethersessionseventscontent) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content|
|[**adminTetherSessionsGet**](#admintethersessionsget) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session|
|[**adminTetherSessionsList**](#admintethersessionslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions|
|[**adminTetherSettingsGet**](#admintethersettingsget) | **GET** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings|
|[**adminTetherSettingsUpdate**](#admintethersettingsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings|
|[**adminTetherTokensCreate**](#admintethertokenscreate) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token|
|[**adminTetherTokensDelete**](#admintethertokensdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token|
|[**adminTetherTokensList**](#admintethertokenslist) | **GET** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens|
|[**adminTetherTokensRevoke**](#admintethertokensrevoke) | **POST** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token|

# **adminTetherDevicesApprove**
> AdminPoppyUpdateResponse adminTetherDevicesApprove()

Accepts a device that waits for approval. It sends its records at its next sync.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let deviceId: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherDevicesApprove(
    orgId,
    deviceId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **deviceId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The device |  -  |
|**404** | No such device |  -  |
|**409** | conflict: the device does not wait for approval, or the organization\&#39;s device allowance is used up (the message says how many devices it may have and how to get more) |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesGet**
> AdminPoppyUpdateResponse adminTetherDevicesGet()

One computer: its state, the people on it, and the coding tools that are used there.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let deviceId: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherDevicesGet(
    orgId,
    deviceId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **deviceId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The device |  -  |
|**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesInventory**
> AdminTetherDevicesListResponse adminTetherDevicesInventory()

The instruction, rules, settings, hook, permission and MCP files that the device reported, system-level files first, then by OS account and path. The inventory holds paths, hashes and facts. It never holds the content of a file or the value of a secret: `secret_vars` are the names of the variables, headers or options that hold one. A path is `sha256:<hex>` when the collection policy hashes paths. Files that the device has not reported within the organization\'s retention period are not returned.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let deviceId: string; // (default to undefined)
let page: number; // (optional) (default to 1)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherDevicesInventory(
    orgId,
    deviceId,
    page,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **deviceId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] |  | (optional) defaults to 1|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherDevicesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A page of files |  -  |
|**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesInventoryChanges**
> AdminTetherDevicesListResponse adminTetherDevicesInventoryChanges()

What differed between two reports of the device, newest first: a new file, a changed file, a removed file, each with its findings (a new hook, a switch to acting without asking, a changed API address, a new or changed MCP server). The first report of a device and OS account is the starting point and lists no change. `alerting` says that a finding of the change raises an alert. Changes older than the organization\'s retention period are not returned.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let deviceId: string; // (default to undefined)
let page: number; // (optional) (default to 1)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherDevicesInventoryChanges(
    orgId,
    deviceId,
    page,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **deviceId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] |  | (optional) defaults to 1|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherDevicesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A page of changes |  -  |
|**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesList**
> AdminTetherDevicesListResponse adminTetherDevicesList()

The computers that are enrolled in Lumo Tether, newest enrollment first.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let status: 'all' | 'active' | 'pending' | 'revoked'; // (optional) (default to 'all')
let search: string; //Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. (optional) (default to undefined)
let page: number; // (optional) (default to 1)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherDevicesList(
    orgId,
    status,
    search,
    page,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **status** | [**&#39;all&#39; | &#39;active&#39; | &#39;pending&#39; | &#39;revoked&#39;**]**Array<&#39;all&#39; &#124; &#39;active&#39; &#124; &#39;pending&#39; &#124; &#39;revoked&#39;>** |  | (optional) defaults to 'all'|
| **search** | [**string**] | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | (optional) defaults to undefined|
| **page** | [**number**] |  | (optional) defaults to 1|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherDevicesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A page of devices |  -  |
|**422** | validation_error: unknown status |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherDevicesRevoke**
> AdminPoppyUpdateResponse adminTetherDevicesRevoke()

Refuses every later request of the device. Another device can then enroll in its place. Its records stay. A device that is already revoked stays as it is.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let deviceId: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherDevicesRevoke(
    orgId,
    deviceId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **deviceId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The device |  -  |
|**404** | No such device |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherEventsList**
> AdminTetherSessionsEventsResponse adminTetherEventsList()

Prompts, commands, file changes and tool calls of every device, newest first, without content. Without `from`, the last 30 days. Times are UTC. Records older than the organization\'s retention period are never returned.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let person: string; // (optional) (default to undefined)
let computer: string; // (optional) (default to undefined)
let repo: string; // (optional) (default to undefined)
let tool: 'claude-code' | 'codex' | 'copilot' | 'cursor' | 'windsurf' | 'devin' | 'kiro'; // (optional) (default to undefined)
let kind: 'session.start' | 'session.end' | 'prompt.submit' | 'tool.pre' | 'tool.post' | 'subagent.stop' | 'turn.stop' | 'notice' | 'model.usage'; // (optional) (default to undefined)
let category: 'sessions' | 'prompts' | 'shell' | 'shell_output' | 'file_reads' | 'file_edits' | 'mcp' | 'web' | 'skills' | 'subagents' | 'model' | 'other'; // (optional) (default to undefined)
let risk: 'read' | 'write' | 'execute' | 'external' | 'destructive' | 'admin'; // (optional) (default to undefined)
let outcome: 'succeeded' | 'failed' | 'denied' | 'blocked' | 'would_block' | 'would_ask' | 'asked'; //`blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`). (optional) (default to undefined)
let from: string; // (optional) (default to undefined)
let to: string; // (optional) (default to undefined)
let cursor: string; //`next_cursor` of the previous answer. (optional) (default to undefined)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherEventsList(
    orgId,
    person,
    computer,
    repo,
    tool,
    kind,
    category,
    risk,
    outcome,
    from,
    to,
    cursor,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **person** | [**string**] |  | (optional) defaults to undefined|
| **computer** | [**string**] |  | (optional) defaults to undefined|
| **repo** | [**string**] |  | (optional) defaults to undefined|
| **tool** | [**&#39;claude-code&#39; | &#39;codex&#39; | &#39;copilot&#39; | &#39;cursor&#39; | &#39;windsurf&#39; | &#39;devin&#39; | &#39;kiro&#39;**]**Array<&#39;claude-code&#39; &#124; &#39;codex&#39; &#124; &#39;copilot&#39; &#124; &#39;cursor&#39; &#124; &#39;windsurf&#39; &#124; &#39;devin&#39; &#124; &#39;kiro&#39;>** |  | (optional) defaults to undefined|
| **kind** | [**&#39;session.start&#39; | &#39;session.end&#39; | &#39;prompt.submit&#39; | &#39;tool.pre&#39; | &#39;tool.post&#39; | &#39;subagent.stop&#39; | &#39;turn.stop&#39; | &#39;notice&#39; | &#39;model.usage&#39;**]**Array<&#39;session.start&#39; &#124; &#39;session.end&#39; &#124; &#39;prompt.submit&#39; &#124; &#39;tool.pre&#39; &#124; &#39;tool.post&#39; &#124; &#39;subagent.stop&#39; &#124; &#39;turn.stop&#39; &#124; &#39;notice&#39; &#124; &#39;model.usage&#39;>** |  | (optional) defaults to undefined|
| **category** | [**&#39;sessions&#39; | &#39;prompts&#39; | &#39;shell&#39; | &#39;shell_output&#39; | &#39;file_reads&#39; | &#39;file_edits&#39; | &#39;mcp&#39; | &#39;web&#39; | &#39;skills&#39; | &#39;subagents&#39; | &#39;model&#39; | &#39;other&#39;**]**Array<&#39;sessions&#39; &#124; &#39;prompts&#39; &#124; &#39;shell&#39; &#124; &#39;shell_output&#39; &#124; &#39;file_reads&#39; &#124; &#39;file_edits&#39; &#124; &#39;mcp&#39; &#124; &#39;web&#39; &#124; &#39;skills&#39; &#124; &#39;subagents&#39; &#124; &#39;model&#39; &#124; &#39;other&#39;>** |  | (optional) defaults to undefined|
| **risk** | [**&#39;read&#39; | &#39;write&#39; | &#39;execute&#39; | &#39;external&#39; | &#39;destructive&#39; | &#39;admin&#39;**]**Array<&#39;read&#39; &#124; &#39;write&#39; &#124; &#39;execute&#39; &#124; &#39;external&#39; &#124; &#39;destructive&#39; &#124; &#39;admin&#39;>** |  | (optional) defaults to undefined|
| **outcome** | [**&#39;succeeded&#39; | &#39;failed&#39; | &#39;denied&#39; | &#39;blocked&#39; | &#39;would_block&#39; | &#39;would_ask&#39; | &#39;asked&#39;**]**Array<&#39;succeeded&#39; &#124; &#39;failed&#39; &#124; &#39;denied&#39; &#124; &#39;blocked&#39; &#124; &#39;would_block&#39; &#124; &#39;would_ask&#39; &#124; &#39;asked&#39;>** | &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | (optional) defaults to undefined|
| **from** | [**string**] |  | (optional) defaults to undefined|
| **to** | [**string**] |  | (optional) defaults to undefined|
| **cursor** | [**string**] | &#x60;next_cursor&#x60; of the previous answer. | (optional) defaults to undefined|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherSessionsEventsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Events |  -  |
|**422** | validation_error: an unknown filter value, an unreadable date or cursor |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherEventsListContent**
> AdminTetherSessionsEventsResponse adminTetherEventsListContent()

Like the list of events, with the recorded prompts, commands, inputs and outputs, and with the same filters. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let person: string; // (optional) (default to undefined)
let computer: string; // (optional) (default to undefined)
let repo: string; // (optional) (default to undefined)
let tool: 'claude-code' | 'codex' | 'copilot' | 'cursor' | 'windsurf' | 'devin' | 'kiro'; // (optional) (default to undefined)
let kind: 'session.start' | 'session.end' | 'prompt.submit' | 'tool.pre' | 'tool.post' | 'subagent.stop' | 'turn.stop' | 'notice' | 'model.usage'; // (optional) (default to undefined)
let category: 'sessions' | 'prompts' | 'shell' | 'shell_output' | 'file_reads' | 'file_edits' | 'mcp' | 'web' | 'skills' | 'subagents' | 'model' | 'other'; // (optional) (default to undefined)
let risk: 'read' | 'write' | 'execute' | 'external' | 'destructive' | 'admin'; // (optional) (default to undefined)
let outcome: 'succeeded' | 'failed' | 'denied' | 'blocked' | 'would_block' | 'would_ask' | 'asked'; //As on the list of events. (optional) (default to undefined)
let from: string; // (optional) (default to undefined)
let to: string; // (optional) (default to undefined)
let cursor: string; // (optional) (default to undefined)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherEventsListContent(
    orgId,
    person,
    computer,
    repo,
    tool,
    kind,
    category,
    risk,
    outcome,
    from,
    to,
    cursor,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **person** | [**string**] |  | (optional) defaults to undefined|
| **computer** | [**string**] |  | (optional) defaults to undefined|
| **repo** | [**string**] |  | (optional) defaults to undefined|
| **tool** | [**&#39;claude-code&#39; | &#39;codex&#39; | &#39;copilot&#39; | &#39;cursor&#39; | &#39;windsurf&#39; | &#39;devin&#39; | &#39;kiro&#39;**]**Array<&#39;claude-code&#39; &#124; &#39;codex&#39; &#124; &#39;copilot&#39; &#124; &#39;cursor&#39; &#124; &#39;windsurf&#39; &#124; &#39;devin&#39; &#124; &#39;kiro&#39;>** |  | (optional) defaults to undefined|
| **kind** | [**&#39;session.start&#39; | &#39;session.end&#39; | &#39;prompt.submit&#39; | &#39;tool.pre&#39; | &#39;tool.post&#39; | &#39;subagent.stop&#39; | &#39;turn.stop&#39; | &#39;notice&#39; | &#39;model.usage&#39;**]**Array<&#39;session.start&#39; &#124; &#39;session.end&#39; &#124; &#39;prompt.submit&#39; &#124; &#39;tool.pre&#39; &#124; &#39;tool.post&#39; &#124; &#39;subagent.stop&#39; &#124; &#39;turn.stop&#39; &#124; &#39;notice&#39; &#124; &#39;model.usage&#39;>** |  | (optional) defaults to undefined|
| **category** | [**&#39;sessions&#39; | &#39;prompts&#39; | &#39;shell&#39; | &#39;shell_output&#39; | &#39;file_reads&#39; | &#39;file_edits&#39; | &#39;mcp&#39; | &#39;web&#39; | &#39;skills&#39; | &#39;subagents&#39; | &#39;model&#39; | &#39;other&#39;**]**Array<&#39;sessions&#39; &#124; &#39;prompts&#39; &#124; &#39;shell&#39; &#124; &#39;shell_output&#39; &#124; &#39;file_reads&#39; &#124; &#39;file_edits&#39; &#124; &#39;mcp&#39; &#124; &#39;web&#39; &#124; &#39;skills&#39; &#124; &#39;subagents&#39; &#124; &#39;model&#39; &#124; &#39;other&#39;>** |  | (optional) defaults to undefined|
| **risk** | [**&#39;read&#39; | &#39;write&#39; | &#39;execute&#39; | &#39;external&#39; | &#39;destructive&#39; | &#39;admin&#39;**]**Array<&#39;read&#39; &#124; &#39;write&#39; &#124; &#39;execute&#39; &#124; &#39;external&#39; &#124; &#39;destructive&#39; &#124; &#39;admin&#39;>** |  | (optional) defaults to undefined|
| **outcome** | [**&#39;succeeded&#39; | &#39;failed&#39; | &#39;denied&#39; | &#39;blocked&#39; | &#39;would_block&#39; | &#39;would_ask&#39; | &#39;asked&#39;**]**Array<&#39;succeeded&#39; &#124; &#39;failed&#39; &#124; &#39;denied&#39; &#124; &#39;blocked&#39; &#124; &#39;would_block&#39; &#124; &#39;would_ask&#39; &#124; &#39;asked&#39;>** | As on the list of events. | (optional) defaults to undefined|
| **from** | [**string**] |  | (optional) defaults to undefined|
| **to** | [**string**] |  | (optional) defaults to undefined|
| **cursor** | [**string**] |  | (optional) defaults to undefined|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherSessionsEventsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Events |  -  |
|**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherPolicyGet**
> AdminPoppyUpdateResponse adminTetherPolicyGet()

What Lumo Tether records on developers\' computers. The rules have their own endpoint; both share one version number.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherPolicyGet(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The policy |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherPolicyUpdate**
> AdminPoppyUpdateResponse adminTetherPolicyUpdate(adminTetherPolicyUpdateRequest)

Send the settings that change; a setting that is not sent keeps its value. Devices apply the new version at their next sync. Tell your developers before you record what they type: in some countries the law or a works council requires it.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration,
    AdminTetherPolicyUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let adminTetherPolicyUpdateRequest: AdminTetherPolicyUpdateRequest; //

const { status, data } = await apiInstance.adminTetherPolicyUpdate(
    orgId,
    adminTetherPolicyUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminTetherPolicyUpdateRequest** | **AdminTetherPolicyUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The stored policy |  -  |
|**409** | conflict: the stored version is another one; &#x60;details.version&#x60; names it |  -  |
|**422** | validation_error: the message names the setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherRulesGet**
> AdminPoppyUpdateResponse adminTetherRulesGet()

The rules that devices apply before a coding agent runs a tool, in order: the first enabled rule that matches decides.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherRulesGet(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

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

# **adminTetherRulesReplace**
> AdminPoppyUpdateResponse adminTetherRulesReplace(adminTetherRulesReplaceRequest)

Replaces the whole list of rules. A rule that is not in `list` is deleted. Keep the `id` of a rule to keep its history; a rule without one gets a new ID. A rule that keeps its `id` and its `effect` also keeps `severity`, `mode`, `monitor_until` and `approver` when they are not sent. The settings of the rule set (`fail`, `message`, `mode`, `monitor_until`, `ask_seconds`) keep their stored value when they are not sent. Devices apply the new version at their next sync. Whether a Deny rule blocks an action also depends on the plan and the device seats: see `mode` in the settings.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration,
    AdminTetherRulesReplaceRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let adminTetherRulesReplaceRequest: AdminTetherRulesReplaceRequest; //

const { status, data } = await apiInstance.adminTetherRulesReplace(
    orgId,
    adminTetherRulesReplaceRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminTetherRulesReplaceRequest** | **AdminTetherRulesReplaceRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The stored rules |  -  |
|**409** | conflict: the stored version is another one; &#x60;details.version&#x60; names it |  -  |
|**422** | validation_error: the message names the rule and the setting |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsEvents**
> AdminTetherSessionsEventsResponse adminTetherSessionsEvents()

What happened in a session, oldest first, 100 events at a time, without content. `has_content` says that content was recorded.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let cursor: string; //`next_cursor` of the previous answer. (optional) (default to undefined)

const { status, data } = await apiInstance.adminTetherSessionsEvents(
    orgId,
    id,
    cursor
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|
| **cursor** | [**string**] | &#x60;next_cursor&#x60; of the previous answer. | (optional) defaults to undefined|


### Return type

**AdminTetherSessionsEventsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Events |  -  |
|**404** | No such session |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsEventsContent**
> AdminTetherSessionsEventsResponse adminTetherSessionsEventsContent()

Like the events of a session, with the recorded prompts, commands, inputs and outputs. Needs the permission `tether.view-content` and the scope `admin:tether-content:read`. Each request is written to the audit log.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)
let cursor: string; //`next_cursor` of the previous answer. (optional) (default to undefined)

const { status, data } = await apiInstance.adminTetherSessionsEventsContent(
    orgId,
    id,
    cursor
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|
| **cursor** | [**string**] | &#x60;next_cursor&#x60; of the previous answer. | (optional) defaults to undefined|


### Return type

**AdminTetherSessionsEventsResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Events |  -  |
|**404** | No such session |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsGet**
> AdminPoppyUpdateResponse adminTetherSessionsGet()


### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherSessionsGet(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The session |  -  |
|**404** | No such session, or it is older than the retention period |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSessionsList**
> AdminTetherDevicesListResponse adminTetherSessionsList()

The sessions of coding agents, latest activity first. Times are UTC. Records older than the organization\'s retention period are never returned.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let person: string; //Part of a name, an email address or an OS account. (optional) (default to undefined)
let computer: string; //Part of a host name, or a device ID. (optional) (default to undefined)
let repo: string; // (optional) (default to undefined)
let tool: 'claude-code' | 'codex' | 'copilot' | 'cursor' | 'windsurf' | 'devin' | 'kiro'; // (optional) (default to undefined)
let from: string; //First day. (optional) (default to undefined)
let to: string; //Last day, included. (optional) (default to undefined)
let page: number; // (optional) (default to 1)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherSessionsList(
    orgId,
    person,
    computer,
    repo,
    tool,
    from,
    to,
    page,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **person** | [**string**] | Part of a name, an email address or an OS account. | (optional) defaults to undefined|
| **computer** | [**string**] | Part of a host name, or a device ID. | (optional) defaults to undefined|
| **repo** | [**string**] |  | (optional) defaults to undefined|
| **tool** | [**&#39;claude-code&#39; | &#39;codex&#39; | &#39;copilot&#39; | &#39;cursor&#39; | &#39;windsurf&#39; | &#39;devin&#39; | &#39;kiro&#39;**]**Array<&#39;claude-code&#39; &#124; &#39;codex&#39; &#124; &#39;copilot&#39; &#124; &#39;cursor&#39; &#124; &#39;windsurf&#39; &#124; &#39;devin&#39; &#124; &#39;kiro&#39;>** |  | (optional) defaults to undefined|
| **from** | [**string**] | First day. | (optional) defaults to undefined|
| **to** | [**string**] | Last day, included. | (optional) defaults to undefined|
| **page** | [**number**] |  | (optional) defaults to 1|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherDevicesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A page of sessions |  -  |
|**422** | validation_error: an unknown filter value or an unreadable date |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSettingsGet**
> AdminTetherSettingsGetResponse adminTetherSettingsGet()

Whether a new device waits for approval, how long records are kept, whether rules deny or only record now, and how many devices may enroll. The mode and the device numbers follow the plan and the device seats; they are read-only here.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherSettingsGet(
    orgId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminTetherSettingsGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The settings |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherSettingsUpdate**
> AdminPoppyUpdateResponse adminTetherSettingsUpdate(adminTetherSettingsUpdateRequest)

A setting that is not sent keeps its value. A shorter retention period deletes older records the next night; they cannot be restored. Switching approval off does not approve the devices that already wait.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration,
    AdminTetherSettingsUpdateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let adminTetherSettingsUpdateRequest: AdminTetherSettingsUpdateRequest; //

const { status, data } = await apiInstance.adminTetherSettingsUpdate(
    orgId,
    adminTetherSettingsUpdateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminTetherSettingsUpdateRequest** | **AdminTetherSettingsUpdateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The stored settings |  -  |
|**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensCreate**
> AdminPoppyUpdateResponse adminTetherTokensCreate(adminTetherTokensCreateRequest)

A computer enrolls with the token without anyone signing in. The answer holds the token; it cannot be read again.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration,
    AdminTetherTokensCreateRequest
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let adminTetherTokensCreateRequest: AdminTetherTokensCreateRequest; //

const { status, data } = await apiInstance.adminTetherTokensCreate(
    orgId,
    adminTetherTokensCreateRequest
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **adminTetherTokensCreateRequest** | **AdminTetherTokensCreateRequest**|  | |
| **orgId** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**201** | The token. &#x60;token&#x60; is returned only here. |  -  |
|**422** | validation_error |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensDelete**
> MessageResponse adminTetherTokensDelete()

Removes a token that was revoked or has expired from the list. A token that can still enroll computers is refused: revoke it first. Computers that the token enrolled stay enrolled.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherTokensDelete(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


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
|**200** | The token is deleted |  -  |
|**404** | No such token |  -  |
|**409** | conflict: the token is neither revoked nor expired |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensList**
> AdminTetherDevicesListResponse adminTetherTokensList()

The enrollment tokens, newest first. The token itself is never returned here, only its first characters.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let page: number; // (optional) (default to 1)
let limit: number; // (optional) (default to 25)

const { status, data } = await apiInstance.adminTetherTokensList(
    orgId,
    page,
    limit
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **page** | [**number**] |  | (optional) defaults to 1|
| **limit** | [**number**] |  | (optional) defaults to 25|


### Return type

**AdminTetherDevicesListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | A page of tokens |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminTetherTokensRevoke**
> AdminPoppyUpdateResponse adminTetherTokensRevoke()

No more computers can enroll with the token. Computers that it enrolled stay enrolled.

### Example

```typescript
import {
    AdminLumoTetherApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminLumoTetherApi(configuration);

let orgId: string; // (default to undefined)
let id: string; // (default to undefined)

const { status, data } = await apiInstance.adminTetherTokensRevoke(
    orgId,
    id
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **id** | [**string**] |  | defaults to undefined|


### Return type

**AdminPoppyUpdateResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The token, without its value |  -  |
|**404** | No such token |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

