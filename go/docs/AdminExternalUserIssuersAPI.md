# \AdminExternalUserIssuersAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**CheckExternalUserToken**](AdminExternalUserIssuersAPI.md#CheckExternalUserToken) | **Post** /orgs/{orgId}/api/v1/admin/external-user-issuers/check | Check a token of an identity provider
[**CreateExternalUserIssuer**](AdminExternalUserIssuersAPI.md#CreateExternalUserIssuer) | **Post** /orgs/{orgId}/api/v1/admin/external-user-issuers | Register an identity provider for users
[**DeleteExternalUserIssuer**](AdminExternalUserIssuersAPI.md#DeleteExternalUserIssuer) | **Delete** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Remove a registered identity provider for users
[**GetExternalUserIssuer**](AdminExternalUserIssuersAPI.md#GetExternalUserIssuer) | **Get** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Get a registered identity provider for users
[**ListExternalUserIssuers**](AdminExternalUserIssuersAPI.md#ListExternalUserIssuers) | **Get** /orgs/{orgId}/api/v1/admin/external-user-issuers | List the registered identity providers for users
[**UpdateExternalUserIssuer**](AdminExternalUserIssuersAPI.md#UpdateExternalUserIssuer) | **Patch** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Change a registered identity provider for users



## CheckExternalUserToken

> AdminAgentsGetResponse CheckExternalUserToken(ctx, orgId).CheckExternalUserTokenRequest(checkExternalUserTokenRequest).Execute()

Check a token of an identity provider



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
	checkExternalUserTokenRequest := *openapiclient.NewCheckExternalUserTokenRequest("Token_example") // CheckExternalUserTokenRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminExternalUserIssuersAPI.CheckExternalUserToken(context.Background(), orgId).CheckExternalUserTokenRequest(checkExternalUserTokenRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminExternalUserIssuersAPI.CheckExternalUserToken``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `CheckExternalUserToken`: AdminAgentsGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminExternalUserIssuersAPI.CheckExternalUserToken`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiCheckExternalUserTokenRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **checkExternalUserTokenRequest** | [**CheckExternalUserTokenRequest**](CheckExternalUserTokenRequest.md) |  | 

### Return type

[**AdminAgentsGetResponse**](AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## CreateExternalUserIssuer

> CreateExternalUserIssuerResponse CreateExternalUserIssuer(ctx, orgId).CreateExternalUserIssuerRequest(createExternalUserIssuerRequest).Execute()

Register an identity provider for users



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
	createExternalUserIssuerRequest := *openapiclient.NewCreateExternalUserIssuerRequest("Customer sign-in", "https://login.example.com", []string{"Audiences_example"}, []string{"Scopes_example"}) // CreateExternalUserIssuerRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminExternalUserIssuersAPI.CreateExternalUserIssuer(context.Background(), orgId).CreateExternalUserIssuerRequest(createExternalUserIssuerRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminExternalUserIssuersAPI.CreateExternalUserIssuer``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `CreateExternalUserIssuer`: CreateExternalUserIssuerResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminExternalUserIssuersAPI.CreateExternalUserIssuer`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiCreateExternalUserIssuerRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **createExternalUserIssuerRequest** | [**CreateExternalUserIssuerRequest**](CreateExternalUserIssuerRequest.md) |  | 

### Return type

[**CreateExternalUserIssuerResponse**](CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## DeleteExternalUserIssuer

> DeleteExternalUserIssuerResponse DeleteExternalUserIssuer(ctx, orgId, id).Execute()

Remove a registered identity provider for users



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
	resp, r, err := apiClient.AdminExternalUserIssuersAPI.DeleteExternalUserIssuer(context.Background(), orgId, id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminExternalUserIssuersAPI.DeleteExternalUserIssuer``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `DeleteExternalUserIssuer`: DeleteExternalUserIssuerResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminExternalUserIssuersAPI.DeleteExternalUserIssuer`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiDeleteExternalUserIssuerRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**DeleteExternalUserIssuerResponse**](DeleteExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetExternalUserIssuer

> CreateExternalUserIssuerResponse GetExternalUserIssuer(ctx, orgId, id).Execute()

Get a registered identity provider for users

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
	resp, r, err := apiClient.AdminExternalUserIssuersAPI.GetExternalUserIssuer(context.Background(), orgId, id).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminExternalUserIssuersAPI.GetExternalUserIssuer``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetExternalUserIssuer`: CreateExternalUserIssuerResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminExternalUserIssuersAPI.GetExternalUserIssuer`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetExternalUserIssuerRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**CreateExternalUserIssuerResponse**](CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListExternalUserIssuers

> ListExternalUserIssuersResponse ListExternalUserIssuers(ctx, orgId).Execute()

List the registered identity providers for users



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
	resp, r, err := apiClient.AdminExternalUserIssuersAPI.ListExternalUserIssuers(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminExternalUserIssuersAPI.ListExternalUserIssuers``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListExternalUserIssuers`: ListExternalUserIssuersResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminExternalUserIssuersAPI.ListExternalUserIssuers`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiListExternalUserIssuersRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**ListExternalUserIssuersResponse**](ListExternalUserIssuersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## UpdateExternalUserIssuer

> UpdateExternalUserIssuerResponse UpdateExternalUserIssuer(ctx, orgId, id).UpdateExternalUserIssuerRequest(updateExternalUserIssuerRequest).Execute()

Change a registered identity provider for users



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
	updateExternalUserIssuerRequest := *openapiclient.NewUpdateExternalUserIssuerRequest() // UpdateExternalUserIssuerRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminExternalUserIssuersAPI.UpdateExternalUserIssuer(context.Background(), orgId, id).UpdateExternalUserIssuerRequest(updateExternalUserIssuerRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminExternalUserIssuersAPI.UpdateExternalUserIssuer``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `UpdateExternalUserIssuer`: UpdateExternalUserIssuerResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminExternalUserIssuersAPI.UpdateExternalUserIssuer`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**id** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiUpdateExternalUserIssuerRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **updateExternalUserIssuerRequest** | [**UpdateExternalUserIssuerRequest**](UpdateExternalUserIssuerRequest.md) |  | 

### Return type

[**UpdateExternalUserIssuerResponse**](UpdateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

