# \AdminMcpAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**AdminMcpLocalServersReady**](AdminMcpAPI.md#AdminMcpLocalServersReady) | **Post** /orgs/{orgId}/api/v1/admin/mcp/local-servers | Register an MCP server on localhost, or get a new key for it
[**AdminMcpServersCreate**](AdminMcpAPI.md#AdminMcpServersCreate) | **Post** /orgs/{orgId}/api/v1/admin/mcp/servers | Register an MCP server
[**AdminMcpServersDelete**](AdminMcpAPI.md#AdminMcpServersDelete) | **Delete** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Delete an MCP server
[**AdminMcpServersGet**](AdminMcpAPI.md#AdminMcpServersGet) | **Get** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Get an MCP server
[**AdminMcpServersGrantsList**](AdminMcpAPI.md#AdminMcpServersGrantsList) | **Get** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants | List the agents allowed to call tools of an MCP server
[**AdminMcpServersGrantsRemove**](AdminMcpAPI.md#AdminMcpServersGrantsRemove) | **Delete** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Remove every grant of an agent on an MCP server
[**AdminMcpServersGrantsSet**](AdminMcpAPI.md#AdminMcpServersGrantsSet) | **Put** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/{agentId} | Set the tools of an MCP server that an agent may call
[**AdminMcpServersList**](AdminMcpAPI.md#AdminMcpServersList) | **Get** /orgs/{orgId}/api/v1/admin/mcp/servers | List MCP servers
[**AdminMcpServersServerKeyCreate**](AdminMcpAPI.md#AdminMcpServersServerKeyCreate) | **Post** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Create or replace the server key of an MCP server
[**AdminMcpServersServerKeyRevoke**](AdminMcpAPI.md#AdminMcpServersServerKeyRevoke) | **Delete** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/server-key | Remove every server key of an MCP server
[**AdminMcpServersToolsApprove**](AdminMcpAPI.md#AdminMcpServersToolsApprove) | **Post** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/approve | Approve tool definitions of an MCP server
[**AdminMcpServersToolsKind**](AdminMcpAPI.md#AdminMcpServersToolsKind) | **Post** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools/kind | Set the kind of a tool of an MCP server
[**AdminMcpServersToolsList**](AdminMcpAPI.md#AdminMcpServersToolsList) | **Get** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/tools | List the tools of an MCP server (tool inventory)
[**AdminMcpServersUserGrantsList**](AdminMcpAPI.md#AdminMcpServersUserGrantsList) | **Get** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users | List the people allowed to call tools of an MCP server
[**AdminMcpServersUserGrantsRemove**](AdminMcpAPI.md#AdminMcpServersUserGrantsRemove) | **Delete** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Remove every grant of a user on an MCP server
[**AdminMcpServersUserGrantsSet**](AdminMcpAPI.md#AdminMcpServersUserGrantsSet) | **Put** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId}/grants/users/{userId} | Set the tools of an MCP server that a user may call
[**PatchAdminMcpServersUpdate**](AdminMcpAPI.md#PatchAdminMcpServersUpdate) | **Patch** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server
[**PutAdminMcpServersUpdate**](AdminMcpAPI.md#PutAdminMcpServersUpdate) | **Put** /orgs/{orgId}/api/v1/admin/mcp/servers/{serverId} | Update an MCP server (same as PATCH: only the fields that are sent change)



## AdminMcpLocalServersReady

> AdminMcpLocalServersReadyResponse AdminMcpLocalServersReady(ctx, orgId).AdminMcpLocalServersReadyRequest(adminMcpLocalServersReadyRequest).Execute()

Register an MCP server on localhost, or get a new key for it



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
	adminMcpLocalServersReadyRequest := *openapiclient.NewAdminMcpLocalServersReadyRequest("http://localhost:8080/mcp") // AdminMcpLocalServersReadyRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpLocalServersReady(context.Background(), orgId).AdminMcpLocalServersReadyRequest(adminMcpLocalServersReadyRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpLocalServersReady``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpLocalServersReady`: AdminMcpLocalServersReadyResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpLocalServersReady`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpLocalServersReadyRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **adminMcpLocalServersReadyRequest** | [**AdminMcpLocalServersReadyRequest**](AdminMcpLocalServersReadyRequest.md) |  | 

### Return type

[**AdminMcpLocalServersReadyResponse**](AdminMcpLocalServersReadyResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersCreate

> AdminMcpServersCreateResponse AdminMcpServersCreate(ctx, orgId).McpServerWrite(mcpServerWrite).Execute()

Register an MCP server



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
	mcpServerWrite := *openapiclient.NewMcpServerWrite() // McpServerWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersCreate(context.Background(), orgId).McpServerWrite(mcpServerWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersCreate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersCreate`: AdminMcpServersCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersCreate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersCreateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md) |  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersDelete

> MessageResponse AdminMcpServersDelete(ctx, orgId, serverId).Execute()

Delete an MCP server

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
	serverId := "serverId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersDelete(context.Background(), orgId, serverId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersDelete``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersDelete`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersDelete`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersDeleteRequest struct via the builder pattern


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


## AdminMcpServersGet

> AdminMcpServersGetResponse AdminMcpServersGet(ctx, orgId, serverId).Execute()

Get an MCP server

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
	serverId := "serverId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersGet(context.Background(), orgId, serverId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersGet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersGet`: AdminMcpServersGetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersGet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersGetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminMcpServersGetResponse**](AdminMcpServersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersGrantsList

> AdminMcpServersGrantsListResponse AdminMcpServersGrantsList(ctx, orgId, serverId).AgentId(agentId).Execute()

List the agents allowed to call tools of an MCP server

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
	serverId := "serverId_example" // string | 
	agentId := "agentId_example" // string | Only the grants of this agent (agentId or numeric id). (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersGrantsList(context.Background(), orgId, serverId).AgentId(agentId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersGrantsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersGrantsList`: AdminMcpServersGrantsListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersGrantsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersGrantsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **agentId** | **string** | Only the grants of this agent (agentId or numeric id). | 

### Return type

[**AdminMcpServersGrantsListResponse**](AdminMcpServersGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersGrantsRemove

> AdminMcpServersGrantsRemoveResponse AdminMcpServersGrantsRemove(ctx, orgId, serverId, agentId).Execute()

Remove every grant of an agent on an MCP server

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
	serverId := "serverId_example" // string | 
	agentId := "agentId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersGrantsRemove(context.Background(), orgId, serverId, agentId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersGrantsRemove``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersGrantsRemove`: AdminMcpServersGrantsRemoveResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersGrantsRemove`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 
**agentId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersGrantsRemoveRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------




### Return type

[**AdminMcpServersGrantsRemoveResponse**](AdminMcpServersGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersGrantsSet

> AdminMcpServersGrantsSetResponse AdminMcpServersGrantsSet(ctx, orgId, serverId, agentId).AdminMcpServersGrantsSetRequest(adminMcpServersGrantsSetRequest).Execute()

Set the tools of an MCP server that an agent may call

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
	serverId := "serverId_example" // string | 
	agentId := "agentId_example" // string | 
	adminMcpServersGrantsSetRequest := *openapiclient.NewAdminMcpServersGrantsSetRequest() // AdminMcpServersGrantsSetRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersGrantsSet(context.Background(), orgId, serverId, agentId).AdminMcpServersGrantsSetRequest(adminMcpServersGrantsSetRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersGrantsSet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersGrantsSet`: AdminMcpServersGrantsSetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersGrantsSet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 
**agentId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersGrantsSetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



 **adminMcpServersGrantsSetRequest** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  | 

### Return type

[**AdminMcpServersGrantsSetResponse**](AdminMcpServersGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersList

> AdminMcpServersListResponse AdminMcpServersList(ctx, orgId).Page(page).Limit(limit).Search(search).Execute()

List MCP servers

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
	limit := int32(56) // int32 | MCP servers per page (1 to 100). (optional) (default to 25)
	search := "search_example" // string | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersList(context.Background(), orgId).Page(page).Limit(limit).Search(search).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersList`: AdminMcpServersListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------

 **page** | **int32** | Page number. | [default to 1]
 **limit** | **int32** | MCP servers per page (1 to 100). | [default to 25]
 **search** | **string** | MCP servers whose name, server ID or resource URI contains this text (case-sensitive). | 

### Return type

[**AdminMcpServersListResponse**](AdminMcpServersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersServerKeyCreate

> AdminMcpServersServerKeyCreateResponse AdminMcpServersServerKeyCreate(ctx, orgId, serverId).AdminMcpServersServerKeyCreateRequest(adminMcpServersServerKeyCreateRequest).Execute()

Create or replace the server key of an MCP server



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
	serverId := "serverId_example" // string | 
	adminMcpServersServerKeyCreateRequest := *openapiclient.NewAdminMcpServersServerKeyCreateRequest() // AdminMcpServersServerKeyCreateRequest |  (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersServerKeyCreate(context.Background(), orgId, serverId).AdminMcpServersServerKeyCreateRequest(adminMcpServersServerKeyCreateRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersServerKeyCreate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersServerKeyCreate`: AdminMcpServersServerKeyCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersServerKeyCreate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersServerKeyCreateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **adminMcpServersServerKeyCreateRequest** | [**AdminMcpServersServerKeyCreateRequest**](AdminMcpServersServerKeyCreateRequest.md) |  | 

### Return type

[**AdminMcpServersServerKeyCreateResponse**](AdminMcpServersServerKeyCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersServerKeyRevoke

> MessageResponse AdminMcpServersServerKeyRevoke(ctx, orgId, serverId).Execute()

Remove every server key of an MCP server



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
	serverId := "serverId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersServerKeyRevoke(context.Background(), orgId, serverId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersServerKeyRevoke``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersServerKeyRevoke`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersServerKeyRevoke`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersServerKeyRevokeRequest struct via the builder pattern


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


## AdminMcpServersToolsApprove

> AdminMcpServersToolsApproveResponse AdminMcpServersToolsApprove(ctx, orgId, serverId).AdminMcpServersToolsApproveRequest(adminMcpServersToolsApproveRequest).Execute()

Approve tool definitions of an MCP server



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
	serverId := "serverId_example" // string | 
	adminMcpServersToolsApproveRequest := *openapiclient.NewAdminMcpServersToolsApproveRequest() // AdminMcpServersToolsApproveRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersToolsApprove(context.Background(), orgId, serverId).AdminMcpServersToolsApproveRequest(adminMcpServersToolsApproveRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersToolsApprove``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersToolsApprove`: AdminMcpServersToolsApproveResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersToolsApprove`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersToolsApproveRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **adminMcpServersToolsApproveRequest** | [**AdminMcpServersToolsApproveRequest**](AdminMcpServersToolsApproveRequest.md) |  | 

### Return type

[**AdminMcpServersToolsApproveResponse**](AdminMcpServersToolsApproveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersToolsKind

> MessageResponse AdminMcpServersToolsKind(ctx, orgId, serverId).AdminMcpServersToolsKindRequest(adminMcpServersToolsKindRequest).Execute()

Set the kind of a tool of an MCP server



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
	serverId := "serverId_example" // string | 
	adminMcpServersToolsKindRequest := *openapiclient.NewAdminMcpServersToolsKindRequest("Name_example") // AdminMcpServersToolsKindRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersToolsKind(context.Background(), orgId, serverId).AdminMcpServersToolsKindRequest(adminMcpServersToolsKindRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersToolsKind``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersToolsKind`: MessageResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersToolsKind`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersToolsKindRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **adminMcpServersToolsKindRequest** | [**AdminMcpServersToolsKindRequest**](AdminMcpServersToolsKindRequest.md) |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersToolsList

> AdminMcpServersToolsListResponse AdminMcpServersToolsList(ctx, orgId, serverId).Include(include).State(state).Execute()

List the tools of an MCP server (tool inventory)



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
	serverId := "serverId_example" // string | 
	include := "include_example" // string |  (optional)
	state := "state_example" // string | Only tools in this state. `waiting` = new or changed. (optional)

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersToolsList(context.Background(), orgId, serverId).Include(include).State(state).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersToolsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersToolsList`: AdminMcpServersToolsListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersToolsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersToolsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **include** | **string** |  | 
 **state** | **string** | Only tools in this state. &#x60;waiting&#x60; &#x3D; new or changed. | 

### Return type

[**AdminMcpServersToolsListResponse**](AdminMcpServersToolsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersUserGrantsList

> AdminMcpServersUserGrantsListResponse AdminMcpServersUserGrantsList(ctx, orgId, serverId).Execute()

List the people allowed to call tools of an MCP server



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
	serverId := "serverId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersUserGrantsList(context.Background(), orgId, serverId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersUserGrantsList``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersUserGrantsList`: AdminMcpServersUserGrantsListResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersUserGrantsList`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersUserGrantsListRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



### Return type

[**AdminMcpServersUserGrantsListResponse**](AdminMcpServersUserGrantsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersUserGrantsRemove

> AdminMcpServersUserGrantsRemoveResponse AdminMcpServersUserGrantsRemove(ctx, orgId, serverId, userId).Execute()

Remove every grant of a user on an MCP server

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
	serverId := "serverId_example" // string | 
	userId := "userId_example" // string | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersUserGrantsRemove(context.Background(), orgId, serverId, userId).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersUserGrantsRemove``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersUserGrantsRemove`: AdminMcpServersUserGrantsRemoveResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersUserGrantsRemove`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 
**userId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersUserGrantsRemoveRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------




### Return type

[**AdminMcpServersUserGrantsRemoveResponse**](AdminMcpServersUserGrantsRemoveResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## AdminMcpServersUserGrantsSet

> AdminMcpServersUserGrantsSetResponse AdminMcpServersUserGrantsSet(ctx, orgId, serverId, userId).AdminMcpServersGrantsSetRequest(adminMcpServersGrantsSetRequest).Execute()

Set the tools of an MCP server that a user may call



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
	serverId := "serverId_example" // string | 
	userId := "userId_example" // string | 
	adminMcpServersGrantsSetRequest := *openapiclient.NewAdminMcpServersGrantsSetRequest() // AdminMcpServersGrantsSetRequest | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.AdminMcpServersUserGrantsSet(context.Background(), orgId, serverId, userId).AdminMcpServersGrantsSetRequest(adminMcpServersGrantsSetRequest).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.AdminMcpServersUserGrantsSet``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `AdminMcpServersUserGrantsSet`: AdminMcpServersUserGrantsSetResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.AdminMcpServersUserGrantsSet`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 
**userId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiAdminMcpServersUserGrantsSetRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------



 **adminMcpServersGrantsSetRequest** | [**AdminMcpServersGrantsSetRequest**](AdminMcpServersGrantsSetRequest.md) |  | 

### Return type

[**AdminMcpServersUserGrantsSetResponse**](AdminMcpServersUserGrantsSetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PatchAdminMcpServersUpdate

> AdminMcpServersCreateResponse PatchAdminMcpServersUpdate(ctx, orgId, serverId).McpServerWrite(mcpServerWrite).Execute()

Update an MCP server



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
	serverId := "serverId_example" // string | 
	mcpServerWrite := *openapiclient.NewMcpServerWrite() // McpServerWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.PatchAdminMcpServersUpdate(context.Background(), orgId, serverId).McpServerWrite(mcpServerWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.PatchAdminMcpServersUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PatchAdminMcpServersUpdate`: AdminMcpServersCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.PatchAdminMcpServersUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiPatchAdminMcpServersUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md) |  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)


## PutAdminMcpServersUpdate

> AdminMcpServersCreateResponse PutAdminMcpServersUpdate(ctx, orgId, serverId).McpServerWrite(mcpServerWrite).Execute()

Update an MCP server (same as PATCH: only the fields that are sent change)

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
	serverId := "serverId_example" // string | 
	mcpServerWrite := *openapiclient.NewMcpServerWrite() // McpServerWrite | 

	configuration := openapiclient.NewConfiguration()
	apiClient := openapiclient.NewAPIClient(configuration)
	resp, r, err := apiClient.AdminMcpAPI.PutAdminMcpServersUpdate(context.Background(), orgId, serverId).McpServerWrite(mcpServerWrite).Execute()
	if err != nil {
		fmt.Fprintf(os.Stderr, "Error when calling `AdminMcpAPI.PutAdminMcpServersUpdate``: %v\n", err)
		fmt.Fprintf(os.Stderr, "Full HTTP response: %v\n", r)
	}
	// response from `PutAdminMcpServersUpdate`: AdminMcpServersCreateResponse
	fmt.Fprintf(os.Stdout, "Response from `AdminMcpAPI.PutAdminMcpServersUpdate`: %v\n", resp)
}
```

### Path Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
**ctx** | **context.Context** | context for authentication, logging, cancellation, deadlines, tracing, etc.
**orgId** | **string** |  | 
**serverId** | **string** |  | 

### Other Parameters

Other parameters are passed through a pointer to a apiPutAdminMcpServersUpdateRequest struct via the builder pattern


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------


 **mcpServerWrite** | [**McpServerWrite**](McpServerWrite.md) |  | 

### Return type

[**AdminMcpServersCreateResponse**](AdminMcpServersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints)
[[Back to Model list]](../README.md#documentation-for-models)
[[Back to README]](../README.md)

