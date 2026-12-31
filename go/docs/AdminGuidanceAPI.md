# \AdminGuidanceAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**GetAttentionFinding**](AdminGuidanceAPI.md#GetAttentionFinding) | **Get** /orgs/{orgId}/api/v1/admin/attention/findings/{findingId} | Get one finding
[**GetAttentionSummary**](AdminGuidanceAPI.md#GetAttentionSummary) | **Get** /orgs/{orgId}/api/v1/admin/attention/summary | Get the summary of \&quot;Needs attention\&quot;
[**GetNextSteps**](AdminGuidanceAPI.md#GetNextSteps) | **Get** /orgs/{orgId}/api/v1/admin/next-steps | Get the next steps
[**ListAttentionFindings**](AdminGuidanceAPI.md#ListAttentionFindings) | **Get** /orgs/{orgId}/api/v1/admin/attention/findings | List the findings of \&quot;Needs attention\&quot;
[**MarkAttentionFindingExpected**](AdminGuidanceAPI.md#MarkAttentionFindingExpected) | **Post** /orgs/{orgId}/api/v1/admin/attention/findings/{findingId}/expected | Answer a finding with \&quot;This was expected\&quot;
[**ResolveAttentionFinding**](AdminGuidanceAPI.md#ResolveAttentionFinding) | **Post** /orgs/{orgId}/api/v1/admin/attention/findings/{findingId}/resolve | Answer a finding with \&quot;Mark as handled\&quot;



## GetAttentionFinding

> GetAttentionFindingResponse GetAttentionFinding(ctx, findingId, orgId).Execute()

Get one finding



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
	findingId := int64(789) // int64 | 
	orgId := "orgId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminGuidanceAPI.GetAttentionFinding(context.Background(), findingId, orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminGuidanceAPI.GetAttentionFinding``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetAttentionFinding`: GetAttentionFindingResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminGuidanceAPI.GetAttentionFinding`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**findingId** | **int64** |  | 
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetAttentionFindingRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**GetAttentionFindingResponse**](GetAttentionFindingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetAttentionSummary

> GetAttentionSummaryResponse GetAttentionSummary(ctx, orgId).Execute()

Get the summary of \"Needs attention\"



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
	resp, r, err := apiClient.AdminGuidanceAPI.GetAttentionSummary(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminGuidanceAPI.GetAttentionSummary``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetAttentionSummary`: GetAttentionSummaryResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminGuidanceAPI.GetAttentionSummary`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetAttentionSummaryRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**GetAttentionSummaryResponse**](GetAttentionSummaryResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetNextSteps

> GetNextStepsResponse GetNextSteps(ctx, orgId).Execute()

Get the next steps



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
	resp, r, err := apiClient.AdminGuidanceAPI.GetNextSteps(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminGuidanceAPI.GetNextSteps``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetNextSteps`: GetNextStepsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminGuidanceAPI.GetNextSteps`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetNextStepsRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**GetNextStepsResponse**](GetNextStepsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListAttentionFindings

> ListAttentionFindingsResponse ListAttentionFindings(ctx, orgId).Status(status).Severity(severity).Page(page).Limit(limit).Execute()

List the findings of \"Needs attention\"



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
	status := "status_example" // string |  (optional) (default to "open")
	severity := "severity_example" // string |  (optional)
	page := int32(56) // int32 |  (optional) (default to 1)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminGuidanceAPI.ListAttentionFindings(context.Background(), orgId).Status(status).Severity(severity).Page(page).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminGuidanceAPI.ListAttentionFindings``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListAttentionFindings`: ListAttentionFindingsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminGuidanceAPI.ListAttentionFindings`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiListAttentionFindingsRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **status** | **string** |  | [default to &quot;open&quot;]
 **severity** | **string** |  | 
 **page** | **int32** |  | [default to 1]
 **limit** | **int32** |  | [default to 25]

### Return type

[**ListAttentionFindingsResponse**](ListAttentionFindingsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## MarkAttentionFindingExpected

> GetAttentionFindingResponse MarkAttentionFindingExpected(ctx, findingId, orgId).Execute()

Answer a finding with \"This was expected\"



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
	findingId := int64(789) // int64 | 
	orgId := "orgId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminGuidanceAPI.MarkAttentionFindingExpected(context.Background(), findingId, orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminGuidanceAPI.MarkAttentionFindingExpected``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `MarkAttentionFindingExpected`: GetAttentionFindingResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminGuidanceAPI.MarkAttentionFindingExpected`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**findingId** | **int64** |  | 
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiMarkAttentionFindingExpectedRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**GetAttentionFindingResponse**](GetAttentionFindingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ResolveAttentionFinding

> GetAttentionFindingResponse ResolveAttentionFinding(ctx, findingId, orgId).Execute()

Answer a finding with \"Mark as handled\"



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
	findingId := int64(789) // int64 | 
	orgId := "orgId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminGuidanceAPI.ResolveAttentionFinding(context.Background(), findingId, orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminGuidanceAPI.ResolveAttentionFinding``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ResolveAttentionFinding`: GetAttentionFindingResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminGuidanceAPI.ResolveAttentionFinding`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**findingId** | **int64** |  | 
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiResolveAttentionFindingRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**GetAttentionFindingResponse**](GetAttentionFindingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

