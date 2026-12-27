# AdminOAuthClientsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminClientsCimdCheck**](AdminOAuthClientsAPI.md#adminclientscimdcheck) | **POST** /orgs/{orgId}/api/v1/admin/clients/cimd/check | Check a Client ID Metadata Document
[**adminClientsGetBranding**](AdminOAuthClientsAPI.md#adminclientsgetbranding) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Get an OAuth client&#39;s login and consent page branding
[**createAuthorizationDetailsType**](AdminOAuthClientsAPI.md#createauthorizationdetailstype) | **POST** /orgs/{orgId}/api/v1/admin/authorization-details-types | Create an authorization details type
[**createClient**](AdminOAuthClientsAPI.md#createclient) | **POST** /orgs/{orgId}/api/v1/admin/clients | Create an OAuth client
[**deleteAuthorizationDetailsType**](AdminOAuthClientsAPI.md#deleteauthorizationdetailstype) | **DELETE** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Delete an authorization details type
[**deleteClient**](AdminOAuthClientsAPI.md#deleteclient) | **DELETE** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Delete an OAuth client
[**disableClient**](AdminOAuthClientsAPI.md#disableclient) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/disable | Disable an OAuth client
[**enableClient**](AdminOAuthClientsAPI.md#enableclient) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/enable | Enable an OAuth client
[**getAuthorizationDetailsType**](AdminOAuthClientsAPI.md#getauthorizationdetailstype) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Get an authorization details type
[**getClient**](AdminOAuthClientsAPI.md#getclient) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Get an OAuth client
[**listAuthorizationDetailsTypes**](AdminOAuthClientsAPI.md#listauthorizationdetailstypes) | **GET** /orgs/{orgId}/api/v1/admin/authorization-details-types | List the organization&#39;s authorization details types
[**listClientScopes**](AdminOAuthClientsAPI.md#listclientscopes) | **GET** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | List the scopes granted to an OAuth client
[**listClients**](AdminOAuthClientsAPI.md#listclients) | **GET** /orgs/{orgId}/api/v1/admin/clients | List OAuth clients
[**patchAdminClientsUpdateBranding**](AdminOAuthClientsAPI.md#patchadminclientsupdatebranding) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Change keys of an OAuth client&#39;s login and/or consent page branding
[**patchClient**](AdminOAuthClientsAPI.md#patchclient) | **PATCH** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client
[**putAdminClientsUpdateBranding**](AdminOAuthClientsAPI.md#putadminclientsupdatebranding) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/branding | Replace an OAuth client&#39;s login and/or consent page branding
[**rotateClientSecret**](AdminOAuthClientsAPI.md#rotateclientsecret) | **POST** /orgs/{orgId}/api/v1/admin/clients/{clientId}/rotate-secret | Rotate an OAuth client secret
[**setClientScopes**](AdminOAuthClientsAPI.md#setclientscopes) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId}/scopes | Replace the scopes granted to an OAuth client
[**updateAuthorizationDetailsType**](AdminOAuthClientsAPI.md#updateauthorizationdetailstype) | **PATCH** /orgs/{orgId}/api/v1/admin/authorization-details-types/{typeId} | Update an authorization details type (only the fields that are sent change; type cannot change)
[**updateClient**](AdminOAuthClientsAPI.md#updateclient) | **PUT** /orgs/{orgId}/api/v1/admin/clients/{clientId} | Update an OAuth client (same as PATCH: only the fields that are sent change)


# **adminClientsCimdCheck**
```swift
    open class func adminClientsCimdCheck(orgId: String, adminClientsCimdCheckRequest: AdminClientsCimdCheckRequest, completion: @escaping (_ data: AdminClientsCimdCheckResponse?, _ error: Error?) -> Void)
```

Check a Client ID Metadata Document

Fetches and validates the metadata document at `client_id` exactly as the authorization server does (SSRF guard, domain allow-list, size and content-type limits, schema rules) and returns the effective client: redirect URIs, grant types and scopes after the organization policy is applied, plus what the document asked for that was dropped. Works even while CIMD is switched off for the organization (`enabled: false`), so a document can be validated before the switch is flipped. Nothing is registered or stored. `refresh: true` discards the cached copy first.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminClientsCimdCheckRequest = AdminClientsCimdCheckRequest(clientId: "clientId_example", refresh: false) // AdminClientsCimdCheckRequest | 

// Check a Client ID Metadata Document
AdminOAuthClientsAPI.adminClientsCimdCheck(orgId: orgId, adminClientsCimdCheckRequest: adminClientsCimdCheckRequest) { (response, error) in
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
 **adminClientsCimdCheckRequest** | [**AdminClientsCimdCheckRequest**](AdminClientsCimdCheckRequest.md) |  | 

### Return type

[**AdminClientsCimdCheckResponse**](AdminClientsCimdCheckResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminClientsGetBranding**
```swift
    open class func adminClientsGetBranding(orgId: String, clientId: String, completion: @escaping (_ data: AdminClientsGetBrandingResponse?, _ error: Error?) -> Void)
```

Get an OAuth client's login and consent page branding

Needs `branding.view` and `clients.view`. Login settings use the same keys as the organization branding settings (GET /settings/branding); a missing or null value means \"same as the organization\".

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Get an OAuth client's login and consent page branding
AdminOAuthClientsAPI.adminClientsGetBranding(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**AdminClientsGetBrandingResponse**](AdminClientsGetBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createAuthorizationDetailsType**
```swift
    open class func createAuthorizationDetailsType(orgId: String, authorizationDetailsTypeWrite: AuthorizationDetailsTypeWrite, completion: @escaping (_ data: CreateAuthorizationDetailsTypeResponse?, _ error: Error?) -> Void)
```

Create an authorization details type

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let authorizationDetailsTypeWrite = AuthorizationDetailsTypeWrite(type: "type_example", name: "name_example", description: "description_example", allowedFields: ["allowedFields_example"], allowedActions: ["allowedActions_example"]) // AuthorizationDetailsTypeWrite | 

// Create an authorization details type
AdminOAuthClientsAPI.createAuthorizationDetailsType(orgId: orgId, authorizationDetailsTypeWrite: authorizationDetailsTypeWrite) { (response, error) in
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
 **authorizationDetailsTypeWrite** | [**AuthorizationDetailsTypeWrite**](AuthorizationDetailsTypeWrite.md) |  | 

### Return type

[**CreateAuthorizationDetailsTypeResponse**](CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **createClient**
```swift
    open class func createClient(orgId: String, oAuthClientWrite: OAuthClientWrite, completion: @escaping (_ data: CreateClientResponse?, _ error: Error?) -> Void)
```

Create an OAuth client

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let oAuthClientWrite = OAuthClientWrite(name: "name_example", redirectUris: ["redirectUris_example"], scopes: ["scopes_example"], grantTypes: ["grantTypes_example"], isConfidential: false, requiresPkce: false, cibaEnabled: false, allowedOrigins: ["allowedOrigins_example"], postLogoutRedirectUris: ["postLogoutRedirectUris_example"], frontchannelLogoutUri: "frontchannelLogoutUri_example", backchannelLogoutUri: "backchannelLogoutUri_example", gdprWebhookUrl: "gdprWebhookUrl_example", gdprContactEmail: "gdprContactEmail_example", accessTokenFormat: "accessTokenFormat_example", tokenEndpointAuthMethod: "tokenEndpointAuthMethod_example", jwksUri: "jwksUri_example", jwks: "TODO", fapiMode: "fapiMode_example", requirePar: false, dpopBoundAccessTokens: false, attestationBasedAuthEnabled: false, attesterIssuer: "attesterIssuer_example", attesterJwksUri: "attesterJwksUri_example", tokenExchangeEnabled: false, audienceUris: ["audienceUris_example"], authorizationDetailsTypes: ["authorizationDetailsTypes_example"]) // OAuthClientWrite | 

// Create an OAuth client
AdminOAuthClientsAPI.createClient(orgId: orgId, oAuthClientWrite: oAuthClientWrite) { (response, error) in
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
 **oAuthClientWrite** | [**OAuthClientWrite**](OAuthClientWrite.md) |  | 

### Return type

[**CreateClientResponse**](CreateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteAuthorizationDetailsType**
```swift
    open class func deleteAuthorizationDetailsType(orgId: String, typeId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete an authorization details type

Takes the type off every application of the organization. Tokens already issued keep their details until they expire; refreshed tokens no longer carry details of this type.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let typeId = "typeId_example" // String | 

// Delete an authorization details type
AdminOAuthClientsAPI.deleteAuthorizationDetailsType(orgId: orgId, typeId: typeId) { (response, error) in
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
 **typeId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **deleteClient**
```swift
    open class func deleteClient(orgId: String, clientId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete an OAuth client

Deletes a registered client and revokes its tokens. A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. A client that registered itself (an external client from a Client ID Metadata Document, or a connection to the LumoAuth MCP server) is never deleted (409): disable it to refuse it in the organization.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Delete an OAuth client
AdminOAuthClientsAPI.deleteClient(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **disableClient**
```swift
    open class func disableClient(orgId: String, clientId: String, completion: @escaping (_ data: EnableClientResponse?, _ error: Error?) -> Void)
```

Disable an OAuth client

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Disable an OAuth client
AdminOAuthClientsAPI.disableClient(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**EnableClientResponse**](EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **enableClient**
```swift
    open class func enableClient(orgId: String, clientId: String, completion: @escaping (_ data: EnableClientResponse?, _ error: Error?) -> Void)
```

Enable an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Enable an OAuth client
AdminOAuthClientsAPI.enableClient(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**EnableClientResponse**](EnableClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getAuthorizationDetailsType**
```swift
    open class func getAuthorizationDetailsType(orgId: String, typeId: String, completion: @escaping (_ data: GetAuthorizationDetailsTypeResponse?, _ error: Error?) -> Void)
```

Get an authorization details type

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let typeId = "typeId_example" // String | 

// Get an authorization details type
AdminOAuthClientsAPI.getAuthorizationDetailsType(orgId: orgId, typeId: typeId) { (response, error) in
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
 **typeId** | **String** |  | 

### Return type

[**GetAuthorizationDetailsTypeResponse**](GetAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **getClient**
```swift
    open class func getClient(orgId: String, clientId: String, completion: @escaping (_ data: GetClientResponse?, _ error: Error?) -> Void)
```

Get an OAuth client

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Get an OAuth client
AdminOAuthClientsAPI.getClient(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**GetClientResponse**](GetClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listAuthorizationDetailsTypes**
```swift
    open class func listAuthorizationDetailsTypes(orgId: String, completion: @escaping (_ data: ListAuthorizationDetailsTypesResponse?, _ error: Error?) -> Void)
```

List the organization's authorization details types

The RFC 9396 authorization details types that the organization's applications may request in a user sign-in (authorization_details). Discovery lists their identifiers as authorization_details_types_supported.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// List the organization's authorization details types
AdminOAuthClientsAPI.listAuthorizationDetailsTypes(orgId: orgId) { (response, error) in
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

### Return type

[**ListAuthorizationDetailsTypesResponse**](ListAuthorizationDetailsTypesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listClientScopes**
```swift
    open class func listClientScopes(orgId: String, clientId: String, completion: @escaping (_ data: ListClientScopesResponse?, _ error: Error?) -> Void)
```

List the scopes granted to an OAuth client

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// List the scopes granted to an OAuth client
AdminOAuthClientsAPI.listClientScopes(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**ListClientScopesResponse**](ListClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **listClients**
```swift
    open class func listClients(orgId: String, page: Int? = nil, limit: Int? = nil, search: String? = nil, isPublic: Bool? = nil, completion: @escaping (_ data: ListClientsResponse?, _ error: Error?) -> Void)
```

List OAuth clients

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let page = 987 // Int | Page number. (optional) (default to 1)
let limit = 987 // Int | Clients per page (1 to 100). (optional) (default to 25)
let search = "search_example" // String | Clients whose name or client ID contains this text (case-sensitive). (optional)
let isPublic = true // Bool | Only public (`true`) or only confidential (`false`) clients. (optional)

// List OAuth clients
AdminOAuthClientsAPI.listClients(orgId: orgId, page: page, limit: limit, search: search, isPublic: isPublic) { (response, error) in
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
 **page** | **Int** | Page number. | [optional] [default to 1]
 **limit** | **Int** | Clients per page (1 to 100). | [optional] [default to 25]
 **search** | **String** | Clients whose name or client ID contains this text (case-sensitive). | [optional] 
 **isPublic** | **Bool** | Only public (&#x60;true&#x60;) or only confidential (&#x60;false&#x60;) clients. | [optional] 

### Return type

[**ListClientsResponse**](ListClientsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminClientsUpdateBranding**
```swift
    open class func patchAdminClientsUpdateBranding(orgId: String, clientId: String, adminClientsGetBrandingResponseData: AdminClientsGetBrandingResponseData? = nil, completion: @escaping (_ data: PatchAdminClientsUpdateBrandingResponse?, _ error: Error?) -> Void)
```

Change keys of an OAuth client's login and/or consent page branding

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 
let adminClientsGetBrandingResponseData = AdminClientsGetBrandingResponseData(login: "TODO", consent: "TODO") // AdminClientsGetBrandingResponseData |  (optional)

// Change keys of an OAuth client's login and/or consent page branding
AdminOAuthClientsAPI.patchAdminClientsUpdateBranding(orgId: orgId, clientId: clientId, adminClientsGetBrandingResponseData: adminClientsGetBrandingResponseData) { (response, error) in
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
 **clientId** | **String** |  | 
 **adminClientsGetBrandingResponseData** | [**AdminClientsGetBrandingResponseData**](AdminClientsGetBrandingResponseData.md) |  | [optional] 

### Return type

[**PatchAdminClientsUpdateBrandingResponse**](PatchAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchClient**
```swift
    open class func patchClient(orgId: String, clientId: String, oAuthClientWrite: OAuthClientWrite, completion: @escaping (_ data: UpdateClientResponse?, _ error: Error?) -> Void)
```

Update an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 
let oAuthClientWrite = OAuthClientWrite(name: "name_example", redirectUris: ["redirectUris_example"], scopes: ["scopes_example"], grantTypes: ["grantTypes_example"], isConfidential: false, requiresPkce: false, cibaEnabled: false, allowedOrigins: ["allowedOrigins_example"], postLogoutRedirectUris: ["postLogoutRedirectUris_example"], frontchannelLogoutUri: "frontchannelLogoutUri_example", backchannelLogoutUri: "backchannelLogoutUri_example", gdprWebhookUrl: "gdprWebhookUrl_example", gdprContactEmail: "gdprContactEmail_example", accessTokenFormat: "accessTokenFormat_example", tokenEndpointAuthMethod: "tokenEndpointAuthMethod_example", jwksUri: "jwksUri_example", jwks: "TODO", fapiMode: "fapiMode_example", requirePar: false, dpopBoundAccessTokens: false, attestationBasedAuthEnabled: false, attesterIssuer: "attesterIssuer_example", attesterJwksUri: "attesterJwksUri_example", tokenExchangeEnabled: false, audienceUris: ["audienceUris_example"], authorizationDetailsTypes: ["authorizationDetailsTypes_example"]) // OAuthClientWrite | 

// Update an OAuth client
AdminOAuthClientsAPI.patchClient(orgId: orgId, clientId: clientId, oAuthClientWrite: oAuthClientWrite) { (response, error) in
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
 **clientId** | **String** |  | 
 **oAuthClientWrite** | [**OAuthClientWrite**](OAuthClientWrite.md) |  | 

### Return type

[**UpdateClientResponse**](UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminClientsUpdateBranding**
```swift
    open class func putAdminClientsUpdateBranding(orgId: String, clientId: String, putAdminClientsUpdateBrandingRequest: PutAdminClientsUpdateBrandingRequest? = nil, completion: @escaping (_ data: PutAdminClientsUpdateBrandingResponse?, _ error: Error?) -> Void)
```

Replace an OAuth client's login and/or consent page branding

Needs `branding.edit` and `clients.edit`, as the Branding tab of the application in the portal does.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 
let putAdminClientsUpdateBrandingRequest = PutAdminClientsUpdateBrandingRequest(login: "TODO", consent: "TODO") // PutAdminClientsUpdateBrandingRequest |  (optional)

// Replace an OAuth client's login and/or consent page branding
AdminOAuthClientsAPI.putAdminClientsUpdateBranding(orgId: orgId, clientId: clientId, putAdminClientsUpdateBrandingRequest: putAdminClientsUpdateBrandingRequest) { (response, error) in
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
 **clientId** | **String** |  | 
 **putAdminClientsUpdateBrandingRequest** | [**PutAdminClientsUpdateBrandingRequest**](PutAdminClientsUpdateBrandingRequest.md) |  | [optional] 

### Return type

[**PutAdminClientsUpdateBrandingResponse**](PutAdminClientsUpdateBrandingResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **rotateClientSecret**
```swift
    open class func rotateClientSecret(orgId: String, clientId: String, completion: @escaping (_ data: RotateClientSecretResponse?, _ error: Error?) -> Void)
```

Rotate an OAuth client secret

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Rotate an OAuth client secret
AdminOAuthClientsAPI.rotateClientSecret(orgId: orgId, clientId: clientId) { (response, error) in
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
 **clientId** | **String** |  | 

### Return type

[**RotateClientSecretResponse**](RotateClientSecretResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **setClientScopes**
```swift
    open class func setClientScopes(orgId: String, clientId: String, setClientScopesRequest: SetClientScopesRequest, completion: @escaping (_ data: SetClientScopesResponse?, _ error: Error?) -> Void)
```

Replace the scopes granted to an OAuth client

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403. Adding such a scope needs the same standing.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 
let setClientScopesRequest = SetClientScopesRequest(scopes: ["scopes_example"]) // SetClientScopesRequest | 

// Replace the scopes granted to an OAuth client
AdminOAuthClientsAPI.setClientScopes(orgId: orgId, clientId: clientId, setClientScopesRequest: setClientScopesRequest) { (response, error) in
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
 **clientId** | **String** |  | 
 **setClientScopesRequest** | [**SetClientScopesRequest**](SetClientScopesRequest.md) |  | 

### Return type

[**SetClientScopesResponse**](SetClientScopesResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateAuthorizationDetailsType**
```swift
    open class func updateAuthorizationDetailsType(orgId: String, typeId: String, authorizationDetailsTypeWrite: AuthorizationDetailsTypeWrite, completion: @escaping (_ data: CreateAuthorizationDetailsTypeResponse?, _ error: Error?) -> Void)
```

Update an authorization details type (only the fields that are sent change; type cannot change)

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let typeId = "typeId_example" // String | 
let authorizationDetailsTypeWrite = AuthorizationDetailsTypeWrite(type: "type_example", name: "name_example", description: "description_example", allowedFields: ["allowedFields_example"], allowedActions: ["allowedActions_example"]) // AuthorizationDetailsTypeWrite | 

// Update an authorization details type (only the fields that are sent change; type cannot change)
AdminOAuthClientsAPI.updateAuthorizationDetailsType(orgId: orgId, typeId: typeId, authorizationDetailsTypeWrite: authorizationDetailsTypeWrite) { (response, error) in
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
 **typeId** | **String** |  | 
 **authorizationDetailsTypeWrite** | [**AuthorizationDetailsTypeWrite**](AuthorizationDetailsTypeWrite.md) |  | 

### Return type

[**CreateAuthorizationDetailsTypeResponse**](CreateAuthorizationDetailsTypeResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **updateClient**
```swift
    open class func updateClient(orgId: String, clientId: String, oAuthClientWrite: OAuthClientWrite, completion: @escaping (_ data: UpdateClientResponse?, _ error: Error?) -> Void)
```

Update an OAuth client (same as PATCH: only the fields that are sent change)

A client that can administer the organization (it carries `admin` or an `admin:` scope, is provided by LumoAuth, or is a connection to the LumoAuth MCP server) is changed only by a full administrator (`settings.manage` and `users.delete`); a client with `authz:check` only by a caller with `policies.view`. Otherwise 403.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 
let oAuthClientWrite = OAuthClientWrite(name: "name_example", redirectUris: ["redirectUris_example"], scopes: ["scopes_example"], grantTypes: ["grantTypes_example"], isConfidential: false, requiresPkce: false, cibaEnabled: false, allowedOrigins: ["allowedOrigins_example"], postLogoutRedirectUris: ["postLogoutRedirectUris_example"], frontchannelLogoutUri: "frontchannelLogoutUri_example", backchannelLogoutUri: "backchannelLogoutUri_example", gdprWebhookUrl: "gdprWebhookUrl_example", gdprContactEmail: "gdprContactEmail_example", accessTokenFormat: "accessTokenFormat_example", tokenEndpointAuthMethod: "tokenEndpointAuthMethod_example", jwksUri: "jwksUri_example", jwks: "TODO", fapiMode: "fapiMode_example", requirePar: false, dpopBoundAccessTokens: false, attestationBasedAuthEnabled: false, attesterIssuer: "attesterIssuer_example", attesterJwksUri: "attesterJwksUri_example", tokenExchangeEnabled: false, audienceUris: ["audienceUris_example"], authorizationDetailsTypes: ["authorizationDetailsTypes_example"]) // OAuthClientWrite | 

// Update an OAuth client (same as PATCH: only the fields that are sent change)
AdminOAuthClientsAPI.updateClient(orgId: orgId, clientId: clientId, oAuthClientWrite: oAuthClientWrite) { (response, error) in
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
 **clientId** | **String** |  | 
 **oAuthClientWrite** | [**OAuthClientWrite**](OAuthClientWrite.md) |  | 

### Return type

[**UpdateClientResponse**](UpdateClientResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

