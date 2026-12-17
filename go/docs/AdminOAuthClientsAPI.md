# \AdminOAuthClientsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**AdminClientsCimdCheck**](AdminOAuthClientsAPI.md#AdminClientsCimdCheck) | **Post** /orgs/{orgId}/api/v1/admin/clients/cimd/check | Check a Client ID Metadata Document
[**AdminClientsGetBranding**](AdminOAuthClientsAPI.md#AdminClientsGetBranding) | **Get** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Get an OAuth client&#39;s login and consent page branding
[**CreateAuthorizationDetailsType**](AdminOAuthClientsAPI.md#CreateAuthorizationDetailsType) | **Post** /orgs/{orgId}/api/v1/admin/authorization-details-types | Create an authorization details type
[**CreateClient**](AdminOAuthClientsAPI.md#CreateClient) | **Post** /orgs/{orgId}/api/v1/admin/clients | Create an OAuth client
[**DeleteAuthorizationDetailsType**](AdminOAuthClientsAPI.md#DeleteAuthorizationDetailsType) | **Delete** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Delete an authorization details type
[**DeleteClient**](AdminOAuthClientsAPI.md#DeleteClient) | **Delete** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Delete an OAuth client
[**DisableClient**](AdminOAuthClientsAPI.md#DisableClient) | **Post** /orgs/{orgId}/api/v1/admin/clients/{clientId}/disable | Disable an OAuth client
[**EnableClient**](AdminOAuthClientsAPI.md#EnableClient) | **Post** /orgs/{orgId}/api/v1/admin/clients/{clientId}/enable | Enable an OAuth client
[**GetAuthorizationDetailsType**](AdminOAuthClientsAPI.md#GetAuthorizationDetailsType) | **Get** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Get an authorization details type
[**GetClient**](AdminOAuthClientsAPI.md#GetClient) | **Get** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Get an OAuth client
[**ListAuthorizationDetailsTypes**](AdminOAuthClientsAPI.md#ListAuthorizationDetailsTypes) | **Get** /orgs/{orgId}/api/v1/admin/authorization-details-types | List the organization&#39;s authorization details types
[**ListClientScopes**](AdminOAuthClientsAPI.md#ListClientScopes) | **Get** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | List the scopes granted to an OAuth client
[**ListClients**](AdminOAuthClientsAPI.md#ListClients) | **Get** /orgs/{orgId}/api/v1/admin/clients | List OAuth clients
[**PatchAdminClientsUpdateBranding**](AdminOAuthClientsAPI.md#PatchAdminClientsUpdateBranding) | **Patch** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Change keys of an OAuth client&#39;s login and/or consent page branding
[**PatchClient**](AdminOAuthClientsAPI.md#PatchClient) | **Patch** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client
[**PutAdminClientsUpdateBranding**](AdminOAuthClientsAPI.md#PutAdminClientsUpdateBranding) | **Put** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Replace an OAuth client&#39;s login and/or consent page branding
[**RotateClientSecret**](AdminOAuthClientsAPI.md#RotateClientSecret) | **Post** /orgs/{orgId}/api/v1/admin/clients/{clientId}/rotate-secret | Rotate an OAuth client secret
[**SetClientScopes**](AdminOAuthClientsAPI.md#SetClientScopes) | **Put** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | Replace the scopes granted to an OAuth client
[**UpdateAuthorizationDetailsType**](AdminOAuthClientsAPI.md#UpdateAuthorizationDetailsType) | **Patch** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Update an authorization details type (only the fields that are sent change; type cannot change)
[**UpdateClient**](AdminOAuthClientsAPI.md#UpdateClient) | **Put** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client (same as PATCH: only the fields that are sent change)



## AdminClientsCimdCheck

> AdminClientsCimdCheckResponse AdminClientsCimdCheck(ctx, orgId).AdminClientsCimdCheckRequest(adminClientsCimdCheckRequest).Execute()

Check a Client ID Metadata Document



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
	adminClientsCimdCheckRequest := *openapiclient.NewAdminClientsCimdCheckRequest("https://client.example.com/oauth/metadata.json") // AdminClientsCimdCheckRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.AdminClientsCimdCheck(context.Background(), orgId).AdminClientsCimdCheckRequest(adminClientsCimdCheckRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.AdminClientsCimdCheck``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminClientsCimdCheck`: AdminClientsCimdCheckResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.AdminClientsCimdCheck`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminClientsCimdCheckRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminClientsCimdCheckRequest** | [**AdminClientsCimdCheckRequest**](AdminClientsCimdCheckRequest.md) |  | 

### Return type

[**AdminClientsCimdCheckResponse**](AdminClientsCimdCheckResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminClientsGetBranding

> AdminClientsGetBrandingResponse AdminClientsGetBranding(ctx, orgId, clientId).Execute()

Get an OAuth client's login and consent page branding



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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.AdminClientsGetBranding(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.AdminClientsGetBranding``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminClientsGetBranding`: AdminClientsGetBrandingResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.AdminClientsGetBranding`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminClientsGetBrandingRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminClientsGetBrandingResponse**](AdminClientsGetBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## CreateAuthorizationDetailsType

> CreateAuthorizationDetailsTypeResponse CreateAuthorizationDetailsType(ctx, orgId).AuthorizationDetailsTypeWrite(authorizationDetailsTypeWrite).Execute()

Create an authorization details type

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
	authorizationDetailsTypeWrite := *openapiclient.NewAuthorizationDetailsTypeWrite() // AuthorizationDetailsTypeWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.CreateAuthorizationDetailsType(context.Background(), orgId).AuthorizationDetailsTypeWrite(authorizationDetailsTypeWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.CreateAuthorizationDetailsType``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `CreateAuthorizationDetailsType`: CreateAuthorizationDetailsTypeResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.CreateAuthorizationDetailsType`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiCreateAuthorizationDetailsTypeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **authorizationDetailsTypeWrite** | [**AuthorizationDetailsTypeWrite**](AuthorizationDetailsTypeWrite.md) |  | 

### Return type

[**CreateAuthorizationDetailsTypeResponse**](CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## CreateClient

> CreateClientResponse CreateClient(ctx, orgId).OAuthClientWrite(oAuthClientWrite).Execute()

Create an OAuth client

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
	oAuthClientWrite := *openapiclient.NewOAuthClientWrite() // OAuthClientWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.CreateClient(context.Background(), orgId).OAuthClientWrite(oAuthClientWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.CreateClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `CreateClient`: CreateClientResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.CreateClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiCreateClientRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **oAuthClientWrite** | [**OAuthClientWrite**](OAuthClientWrite.md) |  | 

### Return type

[**CreateClientResponse**](CreateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## DeleteAuthorizationDetailsType

> MessageResponse DeleteAuthorizationDetailsType(ctx, orgId, typeId).Execute()

Delete an authorization details type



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
	typeId := "typeId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.DeleteAuthorizationDetailsType(context.Background(), orgId, typeId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.DeleteAuthorizationDetailsType``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `DeleteAuthorizationDetailsType`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.DeleteAuthorizationDetailsType`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**typeId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiDeleteAuthorizationDetailsTypeRequest struct via the builder pattern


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


## DeleteClient

> MessageResponse DeleteClient(ctx, orgId, clientId).Execute()

Delete an OAuth client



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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.DeleteClient(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.DeleteClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `DeleteClient`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.DeleteClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiDeleteClientRequest struct via the builder pattern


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


## DisableClient

> EnableClientResponse DisableClient(ctx, orgId, clientId).Execute()

Disable an OAuth client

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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.DisableClient(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.DisableClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `DisableClient`: EnableClientResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.DisableClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiDisableClientRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**EnableClientResponse**](EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## EnableClient

> EnableClientResponse EnableClient(ctx, orgId, clientId).Execute()

Enable an OAuth client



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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.EnableClient(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.EnableClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `EnableClient`: EnableClientResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.EnableClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiEnableClientRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**EnableClientResponse**](EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetAuthorizationDetailsType

> GetAuthorizationDetailsTypeResponse GetAuthorizationDetailsType(ctx, orgId, typeId).Execute()

Get an authorization details type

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
	typeId := "typeId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.GetAuthorizationDetailsType(context.Background(), orgId, typeId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.GetAuthorizationDetailsType``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetAuthorizationDetailsType`: GetAuthorizationDetailsTypeResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.GetAuthorizationDetailsType`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**typeId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetAuthorizationDetailsTypeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**GetAuthorizationDetailsTypeResponse**](GetAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## GetClient

> GetClientResponse GetClient(ctx, orgId, clientId).Execute()

Get an OAuth client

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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.GetClient(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.GetClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `GetClient`: GetClientResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.GetClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiGetClientRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**GetClientResponse**](GetClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListAuthorizationDetailsTypes

> ListAuthorizationDetailsTypesResponse ListAuthorizationDetailsTypes(ctx, orgId).Execute()

List the organization's authorization details types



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
	resp, r, err := apiClient.AdminOAuthClientsAPI.ListAuthorizationDetailsTypes(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.ListAuthorizationDetailsTypes``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListAuthorizationDetailsTypes`: ListAuthorizationDetailsTypesResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.ListAuthorizationDetailsTypes`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiListAuthorizationDetailsTypesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**ListAuthorizationDetailsTypesResponse**](ListAuthorizationDetailsTypesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListClientScopes

> ListClientScopesResponse ListClientScopes(ctx, orgId, clientId).Execute()

List the scopes granted to an OAuth client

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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.ListClientScopes(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.ListClientScopes``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListClientScopes`: ListClientScopesResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.ListClientScopes`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiListClientScopesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**ListClientScopesResponse**](ListClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## ListClients

> ListClientsResponse ListClients(ctx, orgId).Page(page).Limit(limit).Search(search).IsPublic(isPublic).Execute()

List OAuth clients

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
	page := int32(56) // int32 | Page number. (optional) (default to 1)
	limit := int32(56) // int32 | Clients per page (1 to 100). (optional) (default to 25)
	search := "search_example" // string | Clients whose name or client ID contains this text (case-sensitive). (optional)
	isPublic := true // bool | Only public (`true`) or only confidential (`false`) clients. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.ListClients(context.Background(), orgId).Page(page).Limit(limit).Search(search).IsPublic(isPublic).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.ListClients``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `ListClients`: ListClientsResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.ListClients`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiListClientsRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **page** | **int32** | Page number. | [default to 1]
 **limit** | **int32** | Clients per page (1 to 100). | [default to 25]
 **search** | **string** | Clients whose name or client ID contains this text (case-sensitive). | 
 **isPublic** | **bool** | Only public (&#x60;true&#x60;) or only confidential (&#x60;false&#x60;) clients. | 

### Return type

[**ListClientsResponse**](ListClientsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PatchAdminClientsUpdateBranding

> PatchAdminClientsUpdateBrandingResponse PatchAdminClientsUpdateBranding(ctx, orgId, clientId).AdminClientsGetBrandingResponseData(adminClientsGetBrandingResponseData).Execute()

Change keys of an OAuth client's login and/or consent page branding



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
	clientId := "clientId_example" // string | 
	adminClientsGetBrandingResponseData := *openapiclient.NewAdminClientsGetBrandingResponseData() // AdminClientsGetBrandingResponseData |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.PatchAdminClientsUpdateBranding(context.Background(), orgId, clientId).AdminClientsGetBrandingResponseData(adminClientsGetBrandingResponseData).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.PatchAdminClientsUpdateBranding``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PatchAdminClientsUpdateBranding`: PatchAdminClientsUpdateBrandingResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.PatchAdminClientsUpdateBranding`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiPatchAdminClientsUpdateBrandingRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **adminClientsGetBrandingResponseData** | [**AdminClientsGetBrandingResponseData**](AdminClientsGetBrandingResponseData.md) |  | 

### Return type

[**PatchAdminClientsUpdateBrandingResponse**](PatchAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PatchClient

> UpdateClientResponse PatchClient(ctx, orgId, clientId).OAuthClientWrite(oAuthClientWrite).Execute()

Update an OAuth client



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
	clientId := "clientId_example" // string | 
	oAuthClientWrite := *openapiclient.NewOAuthClientWrite() // OAuthClientWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.PatchClient(context.Background(), orgId, clientId).OAuthClientWrite(oAuthClientWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.PatchClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PatchClient`: UpdateClientResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.PatchClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiPatchClientRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **oAuthClientWrite** | [**OAuthClientWrite**](OAuthClientWrite.md) |  | 

### Return type

[**UpdateClientResponse**](UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PutAdminClientsUpdateBranding

> PutAdminClientsUpdateBrandingResponse PutAdminClientsUpdateBranding(ctx, orgId, clientId).PutAdminClientsUpdateBrandingRequest(putAdminClientsUpdateBrandingRequest).Execute()

Replace an OAuth client's login and/or consent page branding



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
	clientId := "clientId_example" // string | 
	putAdminClientsUpdateBrandingRequest := *openapiclient.NewPutAdminClientsUpdateBrandingRequest() // PutAdminClientsUpdateBrandingRequest |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.PutAdminClientsUpdateBranding(context.Background(), orgId, clientId).PutAdminClientsUpdateBrandingRequest(putAdminClientsUpdateBrandingRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.PutAdminClientsUpdateBranding``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PutAdminClientsUpdateBranding`: PutAdminClientsUpdateBrandingResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.PutAdminClientsUpdateBranding`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiPutAdminClientsUpdateBrandingRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **putAdminClientsUpdateBrandingRequest** | [**PutAdminClientsUpdateBrandingRequest**](PutAdminClientsUpdateBrandingRequest.md) |  | 

### Return type

[**PutAdminClientsUpdateBrandingResponse**](PutAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## RotateClientSecret

> RotateClientSecretResponse RotateClientSecret(ctx, orgId, clientId).Execute()

Rotate an OAuth client secret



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
	clientId := "clientId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.RotateClientSecret(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.RotateClientSecret``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `RotateClientSecret`: RotateClientSecretResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.RotateClientSecret`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiRotateClientSecretRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**RotateClientSecretResponse**](RotateClientSecretResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## SetClientScopes

> SetClientScopesResponse SetClientScopes(ctx, orgId, clientId).SetClientScopesRequest(setClientScopesRequest).Execute()

Replace the scopes granted to an OAuth client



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
	clientId := "clientId_example" // string | 
	setClientScopesRequest := *openapiclient.NewSetClientScopesRequest([]string{"Scopes_example"}) // SetClientScopesRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.SetClientScopes(context.Background(), orgId, clientId).SetClientScopesRequest(setClientScopesRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.SetClientScopes``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `SetClientScopes`: SetClientScopesResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.SetClientScopes`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiSetClientScopesRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **setClientScopesRequest** | [**SetClientScopesRequest**](SetClientScopesRequest.md) |  | 

### Return type

[**SetClientScopesResponse**](SetClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## UpdateAuthorizationDetailsType

> CreateAuthorizationDetailsTypeResponse UpdateAuthorizationDetailsType(ctx, orgId, typeId).AuthorizationDetailsTypeWrite(authorizationDetailsTypeWrite).Execute()

Update an authorization details type (only the fields that are sent change; type cannot change)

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
	typeId := "typeId_example" // string | 
	authorizationDetailsTypeWrite := *openapiclient.NewAuthorizationDetailsTypeWrite() // AuthorizationDetailsTypeWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.UpdateAuthorizationDetailsType(context.Background(), orgId, typeId).AuthorizationDetailsTypeWrite(authorizationDetailsTypeWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.UpdateAuthorizationDetailsType``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `UpdateAuthorizationDetailsType`: CreateAuthorizationDetailsTypeResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.UpdateAuthorizationDetailsType`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**typeId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiUpdateAuthorizationDetailsTypeRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **authorizationDetailsTypeWrite** | [**AuthorizationDetailsTypeWrite**](AuthorizationDetailsTypeWrite.md) |  | 

### Return type

[**CreateAuthorizationDetailsTypeResponse**](CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## UpdateClient

> UpdateClientResponse UpdateClient(ctx, orgId, clientId).OAuthClientWrite(oAuthClientWrite).Execute()

Update an OAuth client (same as PATCH: only the fields that are sent change)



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
	clientId := "clientId_example" // string | 
	oAuthClientWrite := *openapiclient.NewOAuthClientWrite() // OAuthClientWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminOAuthClientsAPI.UpdateClient(context.Background(), orgId, clientId).OAuthClientWrite(oAuthClientWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminOAuthClientsAPI.UpdateClient``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `UpdateClient`: UpdateClientResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminOAuthClientsAPI.UpdateClient`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiUpdateClientRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **oAuthClientWrite** | [**OAuthClientWrite**](OAuthClientWrite.md) |  | 

### Return type

[**UpdateClientResponse**](UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

