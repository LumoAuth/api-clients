# \AdminCrossAppAccessAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**AdminCrossAppAccessClientGet**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessClientGet) | **Get** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client
[**AdminCrossAppAccessClientUpdate**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessClientUpdate) | **Patch** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
[**AdminCrossAppAccessIssuersCreate**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessIssuersCreate) | **Post** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access
[**AdminCrossAppAccessIssuersDelete**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessIssuersDelete) | **Delete** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access
[**AdminCrossAppAccessIssuersGet**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessIssuersGet) | **Get** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access
[**AdminCrossAppAccessIssuersList**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessIssuersList) | **Get** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access
[**AdminCrossAppAccessIssuersUpdate**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessIssuersUpdate) | **Patch** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change)
[**AdminCrossAppAccessPoliciesCreate**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessPoliciesCreate) | **Post** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy
[**AdminCrossAppAccessPoliciesDelete**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessPoliciesDelete) | **Delete** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy
[**AdminCrossAppAccessPoliciesGet**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessPoliciesGet) | **Get** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy
[**AdminCrossAppAccessPoliciesList**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessPoliciesList) | **Get** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies
[**AdminCrossAppAccessPoliciesUpdate**](AdminCrossAppAccessAPI.md#AdminCrossAppAccessPoliciesUpdate) | **Patch** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change)



## AdminCrossAppAccessClientGet

> AdminCrossAppAccessClientGetResponse AdminCrossAppAccessClientGet(ctx, orgId, clientId).Execute()

Get the Cross App Access flags of an OAuth client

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
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessClientGet(context.Background(), orgId, clientId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessClientGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessClientGet`: AdminCrossAppAccessClientGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessClientGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessClientGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminCrossAppAccessClientGetResponse**](AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessClientUpdate

> AdminCrossAppAccessClientUpdateResponse AdminCrossAppAccessClientUpdate(ctx, orgId, clientId).CrossAppAccessClientWrite(crossAppAccessClientWrite).Execute()

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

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
	crossAppAccessClientWrite := *openapiclient.NewCrossAppAccessClientWrite() // CrossAppAccessClientWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessClientUpdate(context.Background(), orgId, clientId).CrossAppAccessClientWrite(crossAppAccessClientWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessClientUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessClientUpdate`: AdminCrossAppAccessClientUpdateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessClientUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**clientId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessClientUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **crossAppAccessClientWrite** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md) |  | 

### Return type

[**AdminCrossAppAccessClientUpdateResponse**](AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessIssuersCreate

> AdminCrossAppAccessIssuersCreateResponse AdminCrossAppAccessIssuersCreate(ctx, orgId).CrossAppAccessIssuerWrite(crossAppAccessIssuerWrite).Execute()

Register a trusted issuer of Cross App Access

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
	crossAppAccessIssuerWrite := *openapiclient.NewCrossAppAccessIssuerWrite() // CrossAppAccessIssuerWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersCreate(context.Background(), orgId).CrossAppAccessIssuerWrite(crossAppAccessIssuerWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersCreate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessIssuersCreate`: AdminCrossAppAccessIssuersCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersCreate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessIssuersCreateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  | 

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessIssuersDelete

> MessageResponse AdminCrossAppAccessIssuersDelete(ctx, orgId, issuerId).Execute()

Remove a trusted issuer of Cross App Access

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
	issuerId := "issuerId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersDelete(context.Background(), orgId, issuerId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersDelete``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessIssuersDelete`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersDelete`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**issuerId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessIssuersDeleteRequest struct via the builder pattern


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


## AdminCrossAppAccessIssuersGet

> AdminCrossAppAccessIssuersGetResponse AdminCrossAppAccessIssuersGet(ctx, orgId, issuerId).Execute()

Get a trusted issuer of Cross App Access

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
	issuerId := "issuerId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersGet(context.Background(), orgId, issuerId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessIssuersGet`: AdminCrossAppAccessIssuersGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**issuerId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessIssuersGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminCrossAppAccessIssuersGetResponse**](AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessIssuersList

> AdminCrossAppAccessIssuersListResponse AdminCrossAppAccessIssuersList(ctx, orgId).Execute()

List the trusted issuers of Cross App Access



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
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersList(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessIssuersList`: AdminCrossAppAccessIssuersListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessIssuersListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminCrossAppAccessIssuersListResponse**](AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessIssuersUpdate

> AdminCrossAppAccessIssuersCreateResponse AdminCrossAppAccessIssuersUpdate(ctx, orgId, issuerId).CrossAppAccessIssuerWrite(crossAppAccessIssuerWrite).Execute()

Update a trusted issuer of Cross App Access (only the fields that are sent change)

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
	issuerId := "issuerId_example" // string | 
	crossAppAccessIssuerWrite := *openapiclient.NewCrossAppAccessIssuerWrite() // CrossAppAccessIssuerWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersUpdate(context.Background(), orgId, issuerId).CrossAppAccessIssuerWrite(crossAppAccessIssuerWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessIssuersUpdate`: AdminCrossAppAccessIssuersCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessIssuersUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**issuerId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessIssuersUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  | 

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessPoliciesCreate

> AdminCrossAppAccessPoliciesCreateResponse AdminCrossAppAccessPoliciesCreate(ctx, orgId).CrossAppAccessPolicyWrite(crossAppAccessPolicyWrite).Execute()

Create a Cross App Access grant policy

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
	crossAppAccessPolicyWrite := *openapiclient.NewCrossAppAccessPolicyWrite() // CrossAppAccessPolicyWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesCreate(context.Background(), orgId).CrossAppAccessPolicyWrite(crossAppAccessPolicyWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesCreate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessPoliciesCreate`: AdminCrossAppAccessPoliciesCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesCreate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessPoliciesCreateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  | 

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessPoliciesDelete

> MessageResponse AdminCrossAppAccessPoliciesDelete(ctx, orgId, policyId).Execute()

Delete a Cross App Access grant policy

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
	policyId := "policyId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesDelete(context.Background(), orgId, policyId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesDelete``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessPoliciesDelete`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesDelete`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**policyId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessPoliciesDeleteRequest struct via the builder pattern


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


## AdminCrossAppAccessPoliciesGet

> AdminCrossAppAccessPoliciesGetResponse AdminCrossAppAccessPoliciesGet(ctx, orgId, policyId).Execute()

Get a Cross App Access grant policy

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
	policyId := "policyId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesGet(context.Background(), orgId, policyId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessPoliciesGet`: AdminCrossAppAccessPoliciesGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**policyId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessPoliciesGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminCrossAppAccessPoliciesGetResponse**](AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessPoliciesList

> AdminCrossAppAccessPoliciesListResponse AdminCrossAppAccessPoliciesList(ctx, orgId).Execute()

List the Cross App Access grant policies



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
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesList(context.Background(), orgId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessPoliciesList`: AdminCrossAppAccessPoliciesListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessPoliciesListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


### Return type

[**AdminCrossAppAccessPoliciesListResponse**](AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminCrossAppAccessPoliciesUpdate

> AdminCrossAppAccessPoliciesCreateResponse AdminCrossAppAccessPoliciesUpdate(ctx, orgId, policyId).CrossAppAccessPolicyWrite(crossAppAccessPolicyWrite).Execute()

Update a Cross App Access grant policy (only the fields that are sent change)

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
	policyId := "policyId_example" // string | 
	crossAppAccessPolicyWrite := *openapiclient.NewCrossAppAccessPolicyWrite() // CrossAppAccessPolicyWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesUpdate(context.Background(), orgId, policyId).CrossAppAccessPolicyWrite(crossAppAccessPolicyWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminCrossAppAccessPoliciesUpdate`: AdminCrossAppAccessPoliciesCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminCrossAppAccessAPI.AdminCrossAppAccessPoliciesUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**policyId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminCrossAppAccessPoliciesUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  | 

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

