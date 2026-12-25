# AdminActionRecordsApi

All URIs are relative to *https://app.lumoauth.dev*

|Method | HTTP request | Description|
|------------- | ------------- | -------------|
|[**adminActionRecordsExport**](#adminactionrecordsexport) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file|
|[**adminActionRecordsGet**](#adminactionrecordsget) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it|
|[**adminActionRecordsList**](#adminactionrecordslist) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records|

# **adminActionRecordsExport**
> AdminActionRecordsExportResponse adminActionRecordsExport()

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Example

```typescript
import {
    AdminActionRecordsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminActionRecordsApi(configuration);

let orgId: string; // (default to undefined)
let taskId: string; // (optional) (default to undefined)
let traceId: string; // (optional) (default to undefined)

const { status, data } = await apiInstance.adminActionRecordsExport(
    orgId,
    taskId,
    traceId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **taskId** | [**string**] |  | (optional) defaults to undefined|
| **traceId** | [**string**] |  | (optional) defaults to undefined|


### Return type

**AdminActionRecordsExportResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The export file. |  -  |
|**400** | Neither taskId nor traceId was given, a value is not valid, or the selection holds more than 2,000 records. |  -  |
|**404** | No record matches. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminActionRecordsGet**
> AdminActionRecordsGetResponse adminActionRecordsGet()

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Example

```typescript
import {
    AdminActionRecordsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminActionRecordsApi(configuration);

let orgId: string; // (default to undefined)
let recordId: string; // (default to undefined)

const { status, data } = await apiInstance.adminActionRecordsGet(
    orgId,
    recordId
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **recordId** | [**string**] |  | defaults to undefined|


### Return type

**AdminActionRecordsGetResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | The action |  -  |
|**404** | Unknown record, or a record past the audit retention period. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminActionRecordsList**
> AdminActionRecordsListResponse adminActionRecordsList()

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

### Example

```typescript
import {
    AdminActionRecordsApi,
    Configuration
} from '@lumoauth/api-client';

const configuration = new Configuration();
const apiInstance = new AdminActionRecordsApi(configuration);

let orgId: string; // (default to undefined)
let agentId: string; // (optional) (default to undefined)
let event: 'token.issued' | 'token.refused' | 'ask' | 'mcp.tool' | 'jit.request' | 'jit.decision' | 'jit.token' | 'approval.request' | 'approval.decision' | 'limit' | 'grant.redeem' | 'tool_call'; // (optional) (default to undefined)
let result: 'issued' | 'allowed' | 'denied' | 'pending' | 'approved' | 'refused' | 'expired' | 'succeeded' | 'failed' | 'not_run' | 'reported'; // (optional) (default to undefined)
let kind: 'decision' | 'report'; //decision: LumoAuth decided. report: an agent told LumoAuth afterwards. (optional) (default to undefined)
let traceId: string; //The 32 hexadecimal characters of the W3C trace id. (optional) (default to undefined)
let taskId: string; // (optional) (default to undefined)
let grantId: string; //The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). (optional) (default to undefined)
let from: string; // (optional) (default to undefined)
let to: string; // (optional) (default to undefined)
let limit: number; // (optional) (default to 50)
let before: number; //Only records with a lower seq. (optional) (default to undefined)

const { status, data } = await apiInstance.adminActionRecordsList(
    orgId,
    agentId,
    event,
    result,
    kind,
    traceId,
    taskId,
    grantId,
    from,
    to,
    limit,
    before
);
```

### Parameters

|Name | Type | Description  | Notes|
|------------- | ------------- | ------------- | -------------|
| **orgId** | [**string**] |  | defaults to undefined|
| **agentId** | [**string**] |  | (optional) defaults to undefined|
| **event** | [**&#39;token.issued&#39; | &#39;token.refused&#39; | &#39;ask&#39; | &#39;mcp.tool&#39; | &#39;jit.request&#39; | &#39;jit.decision&#39; | &#39;jit.token&#39; | &#39;approval.request&#39; | &#39;approval.decision&#39; | &#39;limit&#39; | &#39;grant.redeem&#39; | &#39;tool_call&#39;**]**Array<&#39;token.issued&#39; &#124; &#39;token.refused&#39; &#124; &#39;ask&#39; &#124; &#39;mcp.tool&#39; &#124; &#39;jit.request&#39; &#124; &#39;jit.decision&#39; &#124; &#39;jit.token&#39; &#124; &#39;approval.request&#39; &#124; &#39;approval.decision&#39; &#124; &#39;limit&#39; &#124; &#39;grant.redeem&#39; &#124; &#39;tool_call&#39;>** |  | (optional) defaults to undefined|
| **result** | [**&#39;issued&#39; | &#39;allowed&#39; | &#39;denied&#39; | &#39;pending&#39; | &#39;approved&#39; | &#39;refused&#39; | &#39;expired&#39; | &#39;succeeded&#39; | &#39;failed&#39; | &#39;not_run&#39; | &#39;reported&#39;**]**Array<&#39;issued&#39; &#124; &#39;allowed&#39; &#124; &#39;denied&#39; &#124; &#39;pending&#39; &#124; &#39;approved&#39; &#124; &#39;refused&#39; &#124; &#39;expired&#39; &#124; &#39;succeeded&#39; &#124; &#39;failed&#39; &#124; &#39;not_run&#39; &#124; &#39;reported&#39;>** |  | (optional) defaults to undefined|
| **kind** | [**&#39;decision&#39; | &#39;report&#39;**]**Array<&#39;decision&#39; &#124; &#39;report&#39;>** | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | (optional) defaults to undefined|
| **traceId** | [**string**] | The 32 hexadecimal characters of the W3C trace id. | (optional) defaults to undefined|
| **taskId** | [**string**] |  | (optional) defaults to undefined|
| **grantId** | [**string**] | The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | (optional) defaults to undefined|
| **from** | [**string**] |  | (optional) defaults to undefined|
| **to** | [**string**] |  | (optional) defaults to undefined|
| **limit** | [**number**] |  | (optional) defaults to 50|
| **before** | [**number**] | Only records with a lower seq. | (optional) defaults to undefined|


### Return type

**AdminActionRecordsListResponse**

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json


### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
|**200** | Action records |  -  |
|**400** | A filter value is not valid (the message names it). |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

