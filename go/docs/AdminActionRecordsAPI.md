# \AdminActionRecordsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**AdminActionRecordsExport**](AdminActionRecordsAPI.md#AdminActionRecordsExport) | **Get** /orgs/{orgId}/api/v1/admin/action-records/export | Export the action records of one task or one trace as a signed file
[**AdminActionRecordsGet**](AdminActionRecordsAPI.md#AdminActionRecordsGet) | **Get** /orgs/{orgId}/api/v1/admin/action-records/{recordId} | Get one action with the records that continue it
[**AdminActionRecordsList**](AdminActionRecordsAPI.md#AdminActionRecordsList) | **Get** /orgs/{orgId}/api/v1/admin/action-records | List action records



## AdminActionRecordsExport

> AdminActionRecordsExportResponse AdminActionRecordsExport(ctx, orgId).TaskId(taskId).TraceId(traceId).Execute()

Export the action records of one task or one trace as a signed file



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/lumoauth/api-clients/go/v2"
)

func main() {
	orgId := "orgId_example" // string | 
	taskId := "taskId_example" // string |  (optional)
	traceId := "traceId_example" // string |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminActionRecordsAPI.AdminActionRecordsExport(context.Background(), orgId).TaskId(taskId).TraceId(traceId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminActionRecordsAPI.AdminActionRecordsExport``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminActionRecordsExport`: AdminActionRecordsExportResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminActionRecordsAPI.AdminActionRecordsExport`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminActionRecordsExportRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **taskId** | **string** |  | 
 **traceId** | **string** |  | 

### Return type

[**AdminActionRecordsExportResponse**](AdminActionRecordsExportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminActionRecordsGet

> AdminActionRecordsGetResponse AdminActionRecordsGet(ctx, orgId, recordId).Execute()

Get one action with the records that continue it



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
	openapiclient "github.com/lumoauth/api-clients/go/v2"
)

func main() {
	orgId := "orgId_example" // string | 
	recordId := "recordId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminActionRecordsAPI.AdminActionRecordsGet(context.Background(), orgId, recordId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminActionRecordsAPI.AdminActionRecordsGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminActionRecordsGet`: AdminActionRecordsGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminActionRecordsAPI.AdminActionRecordsGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**recordId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminActionRecordsGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminActionRecordsGetResponse**](AdminActionRecordsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminActionRecordsList

> AdminActionRecordsListResponse AdminActionRecordsList(ctx, orgId).AgentId(agentId).Event(event).Result(result).Kind(kind).TraceId(traceId).TaskId(taskId).GrantId(grantId).From(from).To(to).Limit(limit).Before(before).Execute()

List action records



### Example

```go
package main

import (
	"context"
	"fmt"
	"os"
    "time"
	openapiclient "github.com/lumoauth/api-clients/go/v2"
)

func main() {
	orgId := "orgId_example" // string | 
	agentId := "agentId_example" // string |  (optional)
	event := "event_example" // string |  (optional)
	result := "result_example" // string |  (optional)
	kind := "kind_example" // string | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. (optional)
	traceId := "traceId_example" // string | The 32 hexadecimal characters of the W3C trace id. (optional)
	taskId := "taskId_example" // string |  (optional)
	grantId := "approval:57" // string | The `grantId` of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). (optional)
	from := time.Now() // time.Time |  (optional)
	to := time.Now() // time.Time |  (optional)
	limit := int32(56) // int32 |  (optional) (default to 50)
	before := int32(56) // int32 | Only records with a lower seq. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminActionRecordsAPI.AdminActionRecordsList(context.Background(), orgId).AgentId(agentId).Event(event).Result(result).Kind(kind).TraceId(traceId).TaskId(taskId).GrantId(grantId).From(from).To(to).Limit(limit).Before(before).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminActionRecordsAPI.AdminActionRecordsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminActionRecordsList`: AdminActionRecordsListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminActionRecordsAPI.AdminActionRecordsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminActionRecordsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **agentId** | **string** |  | 
 **event** | **string** |  | 
 **result** | **string** |  | 
 **kind** | **string** | decision: LumoAuth decided. report: an agent told LumoAuth afterwards. | 
 **traceId** | **string** | The 32 hexadecimal characters of the W3C trace id. | 
 **taskId** | **string** |  | 
 **grantId** | **string** | The &#x60;grantId&#x60; of a record: every record of that just-in-time request or approval (the request, the answer, the token, each use and the reported tool calls). | 
 **from** | **time.Time** |  | 
 **to** | **time.Time** |  | 
 **limit** | **int32** |  | [default to 50]
 **before** | **int32** | Only records with a lower seq. | 

### Return type

[**AdminActionRecordsListResponse**](AdminActionRecordsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

