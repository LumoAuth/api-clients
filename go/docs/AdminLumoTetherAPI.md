# \AdminLumoTetherAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**AdminTetherDevicesApprove**](AdminLumoTetherAPI.md#AdminTetherDevicesApprove) | **Post** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/approve | Approve a Lumo Tether device
[**AdminTetherDevicesGet**](AdminLumoTetherAPI.md#AdminTetherDevicesGet) | **Get** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId} | Get a Lumo Tether device
[**AdminTetherDevicesInventory**](AdminLumoTetherAPI.md#AdminTetherDevicesInventory) | **Get** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory | List the inventory files of a Lumo Tether device
[**AdminTetherDevicesInventoryChanges**](AdminLumoTetherAPI.md#AdminTetherDevicesInventoryChanges) | **Get** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/inventory/changes | List the inventory changes of a Lumo Tether device
[**AdminTetherDevicesList**](AdminLumoTetherAPI.md#AdminTetherDevicesList) | **Get** /orgs/{orgId}/api/v1/admin/tether/devices | List Lumo Tether devices
[**AdminTetherDevicesRevoke**](AdminLumoTetherAPI.md#AdminTetherDevicesRevoke) | **Post** /orgs/{orgId}/api/v1/admin/tether/devices/{deviceId}/revoke | Revoke a Lumo Tether device
[**AdminTetherEventsList**](AdminLumoTetherAPI.md#AdminTetherEventsList) | **Get** /orgs/{orgId}/api/v1/admin/tether/events | List coding agent events
[**AdminTetherEventsListContent**](AdminLumoTetherAPI.md#AdminTetherEventsListContent) | **Get** /orgs/{orgId}/api/v1/admin/tether/events-with-content | List coding agent events with their content
[**AdminTetherPolicyGet**](AdminLumoTetherAPI.md#AdminTetherPolicyGet) | **Get** /orgs/{orgId}/api/v1/admin/tether/policy | Get the Lumo Tether collection policy
[**AdminTetherPolicyUpdate**](AdminLumoTetherAPI.md#AdminTetherPolicyUpdate) | **Put** /orgs/{orgId}/api/v1/admin/tether/policy | Update the Lumo Tether collection policy
[**AdminTetherRulesGet**](AdminLumoTetherAPI.md#AdminTetherRulesGet) | **Get** /orgs/{orgId}/api/v1/admin/tether/rules | Get the Lumo Tether rules
[**AdminTetherRulesReplace**](AdminLumoTetherAPI.md#AdminTetherRulesReplace) | **Put** /orgs/{orgId}/api/v1/admin/tether/rules | Replace the Lumo Tether rules
[**AdminTetherSessionsEvents**](AdminLumoTetherAPI.md#AdminTetherSessionsEvents) | **Get** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events | List the events of a session
[**AdminTetherSessionsEventsContent**](AdminLumoTetherAPI.md#AdminTetherSessionsEventsContent) | **Get** /orgs/{orgId}/api/v1/admin/tether/sessions/{id}/events-with-content | List the events of a session with their content
[**AdminTetherSessionsGet**](AdminLumoTetherAPI.md#AdminTetherSessionsGet) | **Get** /orgs/{orgId}/api/v1/admin/tether/sessions/{id} | Get a coding agent session
[**AdminTetherSessionsList**](AdminLumoTetherAPI.md#AdminTetherSessionsList) | **Get** /orgs/{orgId}/api/v1/admin/tether/sessions | List coding agent sessions
[**AdminTetherSettingsGet**](AdminLumoTetherAPI.md#AdminTetherSettingsGet) | **Get** /orgs/{orgId}/api/v1/admin/tether/settings | Get the Lumo Tether settings
[**AdminTetherSettingsUpdate**](AdminLumoTetherAPI.md#AdminTetherSettingsUpdate) | **Patch** /orgs/{orgId}/api/v1/admin/tether/settings | Update the Lumo Tether settings
[**AdminTetherTokensCreate**](AdminLumoTetherAPI.md#AdminTetherTokensCreate) | **Post** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | Create a Lumo Tether enrollment token
[**AdminTetherTokensDelete**](AdminLumoTetherAPI.md#AdminTetherTokensDelete) | **Delete** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id} | Delete a Lumo Tether enrollment token
[**AdminTetherTokensList**](AdminLumoTetherAPI.md#AdminTetherTokensList) | **Get** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens | List Lumo Tether enrollment tokens
[**AdminTetherTokensRevoke**](AdminLumoTetherAPI.md#AdminTetherTokensRevoke) | **Post** /orgs/{orgId}/api/v1/admin/tether/enrollment-tokens/{id}/revoke | Revoke a Lumo Tether enrollment token



## AdminTetherDevicesApprove

> AdminPoppyUpdateResponse AdminTetherDevicesApprove(ctx, orgId, deviceId).Execute()

Approve a Lumo Tether device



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
	deviceId := "deviceId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherDevicesApprove(context.Background(), orgId, deviceId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherDevicesApprove``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherDevicesApprove`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherDevicesApprove`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**deviceId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherDevicesApproveRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherDevicesGet

> AdminPoppyUpdateResponse AdminTetherDevicesGet(ctx, orgId, deviceId).Execute()

Get a Lumo Tether device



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
	deviceId := "deviceId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherDevicesGet(context.Background(), orgId, deviceId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherDevicesGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherDevicesGet`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherDevicesGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**deviceId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherDevicesGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherDevicesInventory

> AdminTetherDevicesListResponse AdminTetherDevicesInventory(ctx, orgId, deviceId).Page(page).Limit(limit).Execute()

List the inventory files of a Lumo Tether device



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
	deviceId := "deviceId_example" // string | 
	page := int32(56) // int32 |  (optional) (default to 1)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherDevicesInventory(context.Background(), orgId, deviceId).Page(page).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherDevicesInventory``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherDevicesInventory`: AdminTetherDevicesListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherDevicesInventory`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**deviceId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherDevicesInventoryRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **page** | **int32** |  | [default to 1]
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherDevicesInventoryChanges

> AdminTetherDevicesListResponse AdminTetherDevicesInventoryChanges(ctx, orgId, deviceId).Page(page).Limit(limit).Execute()

List the inventory changes of a Lumo Tether device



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
	deviceId := "deviceId_example" // string | 
	page := int32(56) // int32 |  (optional) (default to 1)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherDevicesInventoryChanges(context.Background(), orgId, deviceId).Page(page).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherDevicesInventoryChanges``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherDevicesInventoryChanges`: AdminTetherDevicesListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherDevicesInventoryChanges`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**deviceId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherDevicesInventoryChangesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **page** | **int32** |  | [default to 1]
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherDevicesList

> AdminTetherDevicesListResponse AdminTetherDevicesList(ctx, orgId).Status(status).Search(search).Page(page).Limit(limit).Execute()

List Lumo Tether devices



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
	status := "status_example" // string |  (optional) (default to "all")
	search := "search_example" // string | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. (optional)
	page := int32(56) // int32 |  (optional) (default to 1)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherDevicesList(context.Background(), orgId).Status(status).Search(search).Page(page).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherDevicesList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherDevicesList`: AdminTetherDevicesListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherDevicesList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherDevicesListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **status** | **string** |  | [default to &quot;all&quot;]
 **search** | **string** | Part of a host name, device ID, serial number, or of the name, email address or OS account of a person on the device. | 
 **page** | **int32** |  | [default to 1]
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherDevicesRevoke

> AdminPoppyUpdateResponse AdminTetherDevicesRevoke(ctx, orgId, deviceId).Execute()

Revoke a Lumo Tether device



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
	deviceId := "deviceId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherDevicesRevoke(context.Background(), orgId, deviceId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherDevicesRevoke``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherDevicesRevoke`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherDevicesRevoke`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**deviceId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherDevicesRevokeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherEventsList

> AdminTetherSessionsEventsResponse AdminTetherEventsList(ctx, orgId).Person(person).Computer(computer).Repo(repo).Tool(tool).Kind(kind).Category(category).Risk(risk).Outcome(outcome).From(from).To(to).Cursor(cursor).Limit(limit).Execute()

List coding agent events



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
	person := "person_example" // string |  (optional)
	computer := "computer_example" // string |  (optional)
	repo := "repo_example" // string |  (optional)
	tool := "tool_example" // string |  (optional)
	kind := "kind_example" // string |  (optional)
	category := "category_example" // string |  (optional)
	risk := "risk_example" // string |  (optional)
	outcome := "outcome_example" // string | `blocked`: a rule stopped the action. `would_block` and `would_ask`: a rule matched and only recorded the action. `asked`: a rule put the action to a person or to the developer (the event carries `approval`). (optional)
	from := time.Now() // string |  (optional)
	to := time.Now() // string |  (optional)
	cursor := "cursor_example" // string | `next_cursor` of the previous answer. (optional)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherEventsList(context.Background(), orgId).Person(person).Computer(computer).Repo(repo).Tool(tool).Kind(kind).Category(category).Risk(risk).Outcome(outcome).From(from).To(to).Cursor(cursor).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherEventsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherEventsList`: AdminTetherSessionsEventsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherEventsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherEventsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **person** | **string** |  | 
 **computer** | **string** |  | 
 **repo** | **string** |  | 
 **tool** | **string** |  | 
 **kind** | **string** |  | 
 **category** | **string** |  | 
 **risk** | **string** |  | 
 **outcome** | **string** | &#x60;blocked&#x60;: a rule stopped the action. &#x60;would_block&#x60; and &#x60;would_ask&#x60;: a rule matched and only recorded the action. &#x60;asked&#x60;: a rule put the action to a person or to the developer (the event carries &#x60;approval&#x60;). | 
 **from** | **string** |  | 
 **to** | **string** |  | 
 **cursor** | **string** | &#x60;next_cursor&#x60; of the previous answer. | 
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherEventsListContent

> AdminTetherSessionsEventsResponse AdminTetherEventsListContent(ctx, orgId).Person(person).Computer(computer).Repo(repo).Tool(tool).Kind(kind).Category(category).Risk(risk).Outcome(outcome).From(from).To(to).Cursor(cursor).Limit(limit).Execute()

List coding agent events with their content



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
	person := "person_example" // string |  (optional)
	computer := "computer_example" // string |  (optional)
	repo := "repo_example" // string |  (optional)
	tool := "tool_example" // string |  (optional)
	kind := "kind_example" // string |  (optional)
	category := "category_example" // string |  (optional)
	risk := "risk_example" // string |  (optional)
	outcome := "outcome_example" // string | As on the list of events. (optional)
	from := time.Now() // string |  (optional)
	to := time.Now() // string |  (optional)
	cursor := "cursor_example" // string |  (optional)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherEventsListContent(context.Background(), orgId).Person(person).Computer(computer).Repo(repo).Tool(tool).Kind(kind).Category(category).Risk(risk).Outcome(outcome).From(from).To(to).Cursor(cursor).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherEventsListContent``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherEventsListContent`: AdminTetherSessionsEventsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherEventsListContent`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherEventsListContentRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **person** | **string** |  | 
 **computer** | **string** |  | 
 **repo** | **string** |  | 
 **tool** | **string** |  | 
 **kind** | **string** |  | 
 **category** | **string** |  | 
 **risk** | **string** |  | 
 **outcome** | **string** | As on the list of events. | 
 **from** | **string** |  | 
 **to** | **string** |  | 
 **cursor** | **string** |  | 
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherPolicyGet

> AdminPoppyUpdateResponse AdminTetherPolicyGet(ctx, orgId).Execute()

Get the Lumo Tether collection policy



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
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherPolicyGet(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherPolicyGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherPolicyGet`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherPolicyGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherPolicyGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherPolicyUpdate

> AdminPoppyUpdateResponse AdminTetherPolicyUpdate(ctx, orgId).AdminTetherPolicyUpdateRequest(adminTetherPolicyUpdateRequest).Execute()

Update the Lumo Tether collection policy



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
	adminTetherPolicyUpdateRequest := *openapiclient.NewAdminTetherPolicyUpdateRequest() // AdminTetherPolicyUpdateRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherPolicyUpdate(context.Background(), orgId).AdminTetherPolicyUpdateRequest(adminTetherPolicyUpdateRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherPolicyUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherPolicyUpdate`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherPolicyUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherPolicyUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminTetherPolicyUpdateRequest** | [**AdminTetherPolicyUpdateRequest**](AdminTetherPolicyUpdateRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherRulesGet

> AdminPoppyUpdateResponse AdminTetherRulesGet(ctx, orgId).Execute()

Get the Lumo Tether rules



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
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherRulesGet(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherRulesGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherRulesGet`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherRulesGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherRulesGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherRulesReplace

> AdminPoppyUpdateResponse AdminTetherRulesReplace(ctx, orgId).AdminTetherRulesReplaceRequest(adminTetherRulesReplaceRequest).Execute()

Replace the Lumo Tether rules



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
	adminTetherRulesReplaceRequest := *openapiclient.NewAdminTetherRulesReplaceRequest([]openapiclient.AdminTetherRulesReplaceRequestListItem{*openapiclient.NewAdminTetherRulesReplaceRequestListItem("Name_example", "Effect_example", map[string][]string{"key": []string{"Inner_example"}})}) // AdminTetherRulesReplaceRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherRulesReplace(context.Background(), orgId).AdminTetherRulesReplaceRequest(adminTetherRulesReplaceRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherRulesReplace``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherRulesReplace`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherRulesReplace`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherRulesReplaceRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminTetherRulesReplaceRequest** | [**AdminTetherRulesReplaceRequest**](AdminTetherRulesReplaceRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherSessionsEvents

> AdminTetherSessionsEventsResponse AdminTetherSessionsEvents(ctx, orgId, id).Cursor(cursor).Execute()

List the events of a session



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
	id := "id_example" // string | 
	cursor := "cursor_example" // string | `next_cursor` of the previous answer. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherSessionsEvents(context.Background(), orgId, id).Cursor(cursor).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherSessionsEvents``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherSessionsEvents`: AdminTetherSessionsEventsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherSessionsEvents`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherSessionsEventsRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **cursor** | **string** | &#x60;next_cursor&#x60; of the previous answer. | 

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherSessionsEventsContent

> AdminTetherSessionsEventsResponse AdminTetherSessionsEventsContent(ctx, orgId, id).Cursor(cursor).Execute()

List the events of a session with their content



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
	id := "id_example" // string | 
	cursor := "cursor_example" // string | `next_cursor` of the previous answer. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherSessionsEventsContent(context.Background(), orgId, id).Cursor(cursor).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherSessionsEventsContent``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherSessionsEventsContent`: AdminTetherSessionsEventsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherSessionsEventsContent`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherSessionsEventsContentRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **cursor** | **string** | &#x60;next_cursor&#x60; of the previous answer. | 

### Return type

[**AdminTetherSessionsEventsResponse**](AdminTetherSessionsEventsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherSessionsGet

> AdminPoppyUpdateResponse AdminTetherSessionsGet(ctx, orgId, id).Execute()

Get a coding agent session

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
	id := "id_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherSessionsGet(context.Background(), orgId, id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherSessionsGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherSessionsGet`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherSessionsGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherSessionsGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherSessionsList

> AdminTetherDevicesListResponse AdminTetherSessionsList(ctx, orgId).Person(person).Computer(computer).Repo(repo).Tool(tool).From(from).To(to).Page(page).Limit(limit).Execute()

List coding agent sessions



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
	person := "person_example" // string | Part of a name, an email address or an OS account. (optional)
	computer := "computer_example" // string | Part of a host name, or a device ID. (optional)
	repo := "github.com/acme/app" // string |  (optional)
	tool := "tool_example" // string |  (optional)
	from := time.Now() // string | First day. (optional)
	to := time.Now() // string | Last day, included. (optional)
	page := int32(56) // int32 |  (optional) (default to 1)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherSessionsList(context.Background(), orgId).Person(person).Computer(computer).Repo(repo).Tool(tool).From(from).To(to).Page(page).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherSessionsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherSessionsList`: AdminTetherDevicesListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherSessionsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherSessionsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **person** | **string** | Part of a name, an email address or an OS account. | 
 **computer** | **string** | Part of a host name, or a device ID. | 
 **repo** | **string** |  | 
 **tool** | **string** |  | 
 **from** | **string** | First day. | 
 **to** | **string** | Last day, included. | 
 **page** | **int32** |  | [default to 1]
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherSettingsGet

> AdminTetherSettingsGetResponse AdminTetherSettingsGet(ctx, orgId).Execute()

Get the Lumo Tether settings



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
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherSettingsGet(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherSettingsGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherSettingsGet`: AdminTetherSettingsGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherSettingsGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherSettingsGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminTetherSettingsGetResponse**](AdminTetherSettingsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherSettingsUpdate

> AdminPoppyUpdateResponse AdminTetherSettingsUpdate(ctx, orgId).AdminTetherSettingsUpdateRequest(adminTetherSettingsUpdateRequest).Execute()

Update the Lumo Tether settings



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
	adminTetherSettingsUpdateRequest := *openapiclient.NewAdminTetherSettingsUpdateRequest() // AdminTetherSettingsUpdateRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherSettingsUpdate(context.Background(), orgId).AdminTetherSettingsUpdateRequest(adminTetherSettingsUpdateRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherSettingsUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherSettingsUpdate`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherSettingsUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherSettingsUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminTetherSettingsUpdateRequest** | [**AdminTetherSettingsUpdateRequest**](AdminTetherSettingsUpdateRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherTokensCreate

> AdminPoppyUpdateResponse AdminTetherTokensCreate(ctx, orgId).AdminTetherTokensCreateRequest(adminTetherTokensCreateRequest).Execute()

Create a Lumo Tether enrollment token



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
	adminTetherTokensCreateRequest := *openapiclient.NewAdminTetherTokensCreateRequest("Jamf") // AdminTetherTokensCreateRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherTokensCreate(context.Background(), orgId).AdminTetherTokensCreateRequest(adminTetherTokensCreateRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherTokensCreate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherTokensCreate`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherTokensCreate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherTokensCreateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminTetherTokensCreateRequest** | [**AdminTetherTokensCreateRequest**](AdminTetherTokensCreateRequest.md) |  | 

### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherTokensDelete

> MessageResponse AdminTetherTokensDelete(ctx, orgId, id).Execute()

Delete a Lumo Tether enrollment token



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
	id := "id_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherTokensDelete(context.Background(), orgId, id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherTokensDelete``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherTokensDelete`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherTokensDelete`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherTokensDeleteRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherTokensList

> AdminTetherDevicesListResponse AdminTetherTokensList(ctx, orgId).Page(page).Limit(limit).Execute()

List Lumo Tether enrollment tokens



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
	page := int32(56) // int32 |  (optional) (default to 1)
	limit := int32(56) // int32 |  (optional) (default to 25)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherTokensList(context.Background(), orgId).Page(page).Limit(limit).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherTokensList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherTokensList`: AdminTetherDevicesListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherTokensList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherTokensListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **page** | **int32** |  | [default to 1]
 **limit** | **int32** |  | [default to 25]

### Return type

[**AdminTetherDevicesListResponse**](AdminTetherDevicesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminTetherTokensRevoke

> AdminPoppyUpdateResponse AdminTetherTokensRevoke(ctx, orgId, id).Execute()

Revoke a Lumo Tether enrollment token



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
	id := "id_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminLumoTetherAPI.AdminTetherTokensRevoke(context.Background(), orgId, id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminLumoTetherAPI.AdminTetherTokensRevoke``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminTetherTokensRevoke`: AdminPoppyUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminLumoTetherAPI.AdminTetherTokensRevoke`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminTetherTokensRevokeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminPoppyUpdateResponse**](AdminPoppyUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

