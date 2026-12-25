# \AdminAgentStopsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**AdminAgentStopsKillSwitchTestLast**](AdminAgentStopsAPI.md#AdminAgentStopsKillSwitchTestLast) | **Get** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Get the result of the last kill switch test
[**AdminAgentStopsKillSwitchTestRun**](AdminAgentStopsAPI.md#AdminAgentStopsKillSwitchTestRun) | **Post** /orgs/{orgId}/api/v1/admin/agent-stops/kill-switch-test | Test the kill switch on a disposable agent
[**AdminAgentStopsList**](AdminAgentStopsAPI.md#AdminAgentStopsList) | **Get** /orgs/{orgId}/api/v1/admin/agent-stops | List the stops of agents
[**AdminAgentStopsReport**](AdminAgentStopsAPI.md#AdminAgentStopsReport) | **Get** /orgs/{orgId}/api/v1/admin/agent-stops/{stopId} | Get the containment report of one stop
[**AdminAgentStopsRules**](AdminAgentStopsAPI.md#AdminAgentStopsRules) | **Get** /orgs/{orgId}/api/v1/admin/agent-stops/rules | List the automatic stop rules
[**AdminAgentStopsRulesUpdate**](AdminAgentStopsAPI.md#AdminAgentStopsRulesUpdate) | **Put** /orgs/{orgId}/api/v1/admin/agent-stops/rules | Change automatic stop rules



## AdminAgentStopsKillSwitchTestLast

> AdminAgentStopsKillSwitchTestLastResponse AdminAgentStopsKillSwitchTestLast(ctx, orgId).Execute()

Get the result of the last kill switch test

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

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminAgentStopsAPI.AdminAgentStopsKillSwitchTestLast(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminAgentStopsAPI.AdminAgentStopsKillSwitchTestLast``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminAgentStopsKillSwitchTestLast`: AdminAgentStopsKillSwitchTestLastResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminAgentStopsAPI.AdminAgentStopsKillSwitchTestLast`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminAgentStopsKillSwitchTestLastRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminAgentStopsKillSwitchTestLastResponse**](AdminAgentStopsKillSwitchTestLastResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminAgentStopsKillSwitchTestRun

> AdminAgentStopsKillSwitchTestRunResponse AdminAgentStopsKillSwitchTestRun(ctx, orgId).Execute()

Test the kill switch on a disposable agent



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

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminAgentStopsAPI.AdminAgentStopsKillSwitchTestRun(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminAgentStopsAPI.AdminAgentStopsKillSwitchTestRun``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminAgentStopsKillSwitchTestRun`: AdminAgentStopsKillSwitchTestRunResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminAgentStopsAPI.AdminAgentStopsKillSwitchTestRun`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminAgentStopsKillSwitchTestRunRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminAgentStopsKillSwitchTestRunResponse**](AdminAgentStopsKillSwitchTestRunResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminAgentStopsList

> AdminAgentStopsListResponse AdminAgentStopsList(ctx, orgId).AgentId(agentId).Limit(limit).Execute()

List the stops of agents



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
	agentId := "agentId_example" // string | Only the stops of this agent. (optional)
	limit := int32(56) // int32 |  (optional) (default to 20)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminAgentStopsAPI.AdminAgentStopsList(context.Background(), orgId).AgentId(agentId).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminAgentStopsAPI.AdminAgentStopsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminAgentStopsList`: AdminAgentStopsListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminAgentStopsAPI.AdminAgentStopsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminAgentStopsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **agentId** | **string** | Only the stops of this agent. | 
 **limit** | **int32** |  | [default to 20]

### Return type

[**AdminAgentStopsListResponse**](AdminAgentStopsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminAgentStopsReport

> AdminAgentStopsReportResponse AdminAgentStopsReport(ctx, orgId, stopId).Execute()

Get the containment report of one stop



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
	stopId := "stopId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminAgentStopsAPI.AdminAgentStopsReport(context.Background(), orgId, stopId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminAgentStopsAPI.AdminAgentStopsReport``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminAgentStopsReport`: AdminAgentStopsReportResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminAgentStopsAPI.AdminAgentStopsReport`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**stopId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminAgentStopsReportRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminAgentStopsReportResponse**](AdminAgentStopsReportResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminAgentStopsRules

> AdminAgentStopsRulesResponse AdminAgentStopsRules(ctx, orgId).Execute()

List the automatic stop rules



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

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminAgentStopsAPI.AdminAgentStopsRules(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminAgentStopsAPI.AdminAgentStopsRules``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminAgentStopsRules`: AdminAgentStopsRulesResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminAgentStopsAPI.AdminAgentStopsRules`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminAgentStopsRulesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminAgentStopsRulesUpdate

> AdminAgentStopsRulesResponse AdminAgentStopsRulesUpdate(ctx, orgId).AdminAgentStopsRulesUpdateRequest(adminAgentStopsRulesUpdateRequest).Execute()

Change automatic stop rules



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
	adminAgentStopsRulesUpdateRequest := *openapiclient.NewAdminAgentStopsRulesUpdateRequest() // AdminAgentStopsRulesUpdateRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminAgentStopsAPI.AdminAgentStopsRulesUpdate(context.Background(), orgId).AdminAgentStopsRulesUpdateRequest(adminAgentStopsRulesUpdateRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminAgentStopsAPI.AdminAgentStopsRulesUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminAgentStopsRulesUpdate`: AdminAgentStopsRulesResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminAgentStopsAPI.AdminAgentStopsRulesUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminAgentStopsRulesUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminAgentStopsRulesUpdateRequest** | [**AdminAgentStopsRulesUpdateRequest**](AdminAgentStopsRulesUpdateRequest.md) |  | 

### Return type

[**AdminAgentStopsRulesResponse**](AdminAgentStopsRulesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

