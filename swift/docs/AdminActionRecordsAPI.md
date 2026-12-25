# AdminActionRecordsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminActionRecordsExport**](AdminActionRecordsAPI.md#adminactionrecordsexport) | **GET** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file
[**adminActionRecordsGet**](AdminActionRecordsAPI.md#adminactionrecordsget) | **GET** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it
[**adminActionRecordsList**](AdminActionRecordsAPI.md#adminactionrecordslist) | **GET** /orgs/{orgId}/api/v1/admin/action-records | List action records


# **adminActionRecordsExport**
```swift
    open class func adminActionRecordsExport(orgId: String, taskId: String? = nil, traceId: String? = nil, completion: @escaping (_ data: AdminActionRecordsExportResponse?, _ error: Error?) -> Void)
```

Export the action records of one task or one trace as a signed file

Returns a JSON file with the records in chain order, each with its own signature, a signed manifest that binds the set, and the public keys. The file verifies offline. Give taskId, traceId or both. At most 2,000 records; a larger selection is refused. The export is written to the audit log.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let taskId = "taskId_example" // String |  (optional)
let traceId = "traceId_example" // String |  (optional)

// Export the action records of one task or one trace as a signed file
AdminActionRecordsAPI.adminActionRecordsExport(orgId: orgId, taskId: taskId, traceId: traceId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **taskId** | **String** |  | [optional] 
 **traceId** | **String** |  | [optional] 

### Return type

[**AdminActionRecordsExportResponse**](AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminActionRecordsGet**
```swift
    open class func adminActionRecordsGet(orgId: String, recordId: String, completion: @escaping (_ data: AdminActionRecordsGetResponse?, _ error: Error?) -> Void)
```

Get one action with the records that continue it

The decision record, and under `related` the records that refer to it with `ref`. For the request of an approval or of a just-in-time permission these are the answer, the token and each use of the grant. For a decision or a use they are the tool calls that the agent or an MCP server reported afterwards.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let recordId = "recordId_example" // String | 

// Get one action with the records that continue it
AdminActionRecordsAPI.adminActionRecordsGet(orgId: orgId, recordId: recordId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **recordId** | **String** |  | 

### Return type

[**AdminActionRecordsGetResponse**](AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminActionRecordsList**
```swift
    open class func adminActionRecordsList(orgId: String, agentId: String? = nil, event: Event_adminActionRecordsList? = nil, result: Result_adminActionRecordsList? = nil, kind: Kind_adminActionRecordsList? = nil, traceId: String? = nil, taskId: String? = nil, grantId: String? = nil, from: Date? = nil, to: Date? = nil, limit: Int? = nil, before: Int? = nil, completion: @escaping (_ data: AdminActionRecordsListResponse?, _ error: Error?) -> Void)
```

List action records

Newest first. Page with `before`: pass the `seq` of the last record of a page to get the next older page.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let agentId = "agentId_example" // String |  (optional)
let event = "event_example" // String |  (optional)
let result = "result_example" // String |  (optional)
let kind = "kind_example" // String | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. (optional)
let traceId = "traceId_example" // String | The 32 hexadecimal characters of the W3C trace id. (optional)
let taskId = "taskId_example" // String |  (optional)
let grantId = "grantId_example" // String | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). (optional)
let from = Date() // Date |  (optional)
let to = Date() // Date |  (optional)
let limit = 987 // Int |  (optional) (default to 50)
let before = 987 // Int | Only records with a lower seq. (optional)

// List action records
AdminActionRecordsAPI.adminActionRecordsList(orgId: orgId, agentId: agentId, event: event, result: result, kind: kind, traceId: traceId, taskId: taskId, grantId: grantId, from: from, to: to, limit: limit, before: before) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **agentId** | **String** |  | [optional] 
 **event** | **String** |  | [optional] 
 **result** | **String** |  | [optional] 
 **kind** | **String** | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | [optional] 
 **traceId** | **String** | The 32 hexadecimal characters of the W3C trace id. | [optional] 
 **taskId** | **String** |  | [optional] 
 **grantId** | **String** | The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | [optional] 
 **from** | **Date** |  | [optional] 
 **to** | **Date** |  | [optional] 
 **limit** | **Int** |  | [optional] [default to 50]
 **before** | **Int** | Only records with a lower seq. | [optional] 

### Return type

[**AdminActionRecordsListResponse**](AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

