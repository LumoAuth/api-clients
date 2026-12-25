# WellKnownApi

All URIs are relative to *https://app.lumoauth.dev*

| Method | HTTP request | Description |
|------------- | ------------- | -------------|
| [**getAuthorizationServerMetadata**](WellKnownApi.md#getAuthorizationServerMetadata) | **GET** /orgs/{orgId}/api/v1/.well-known/oauth-authorization-server | OAuth 2.0 authorization server metadata (RFC 8414) |
| [**getJwks**](WellKnownApi.md#getJwks) | **GET** /orgs/{orgId}/api/v1/.well-known/jwks.json | JSON Web Key Set (RFC 7517) |
| [**getOpenidConfiguration**](WellKnownApi.md#getOpenidConfiguration) | **GET** /orgs/{orgId}/api/v1/.well-known/openid-configuration | OpenID Provider configuration (OIDC Discovery 1.0) |
| [**getSsfConfiguration**](WellKnownApi.md#getSsfConfiguration) | **GET** /orgs/{orgId}/api/v1/.well-known/ssf-configuration | SSF transmitter configuration metadata |
| [**oauthCliClientMetadata**](WellKnownApi.md#oauthCliClientMetadata) | **GET** /orgs/{orgId}/api/v1/.well-known/lumoauth-cli.json | Client ID Metadata Document of the LumoAuth CLI |


<a id="getAuthorizationServerMetadata"></a>
# **getAuthorizationServerMetadata**
> AuthorizationServerMetadata getAuthorizationServerMetadata(orgId)

OAuth 2.0 authorization server metadata (RFC 8414)

Public, CORS-enabled and cacheable (Cache-Control: public, max-age&#x3D;3600). Endpoint URLs are rewritten to the organization&#39;s custom domain when one is active. RFC 8414 clients read it from /.well-known/oauth-authorization-server/orgs/{orgId}/api/v1 (the issuer&#39;s path-inserted location) and, on a verified custom domain, from /.well-known/oauth-authorization-server.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.WellKnownApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    WellKnownApi apiInstance = new WellKnownApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      AuthorizationServerMetadata result = apiInstance.getAuthorizationServerMetadata(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WellKnownApi#getAuthorizationServerMetadata");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**AuthorizationServerMetadata**](AuthorizationServerMetadata.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Authorization server metadata. Conditional members: client_id_metadata_document_supported (CIMD on, the default), authorization_grant_profiles_supported and the jwt-bearer grant (Cross App Access resource role, Workload Authorization Grant), op_policy_uri / op_tos_uri (the Privacy policy URL and Terms of service URL of the login page settings, when set). |  -  |
| **404** | invalid_tenant — unknown or inactive organization. |  -  |

<a id="getJwks"></a>
# **getJwks**
> JsonWebKeySet getJwks(orgId)

JSON Web Key Set (RFC 7517)

Public signing keys of the organization (its own signing keys plus any platform keys kept for backward compatibility). Public, CORS-enabled and cacheable (Cache-Control: public, max-age&#x3D;3600).

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.WellKnownApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    WellKnownApi apiInstance = new WellKnownApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      JsonWebKeySet result = apiInstance.getJwks(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WellKnownApi#getJwks");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**JsonWebKeySet**](JsonWebKeySet.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | JWK Set. Each key is an RSA (n, e) or EC (crv, x, y) public JWK with kid, use&#x3D;sig and alg. |  -  |
| **404** | invalid_tenant — unknown or inactive organization. |  -  |

<a id="getOpenidConfiguration"></a>
# **getOpenidConfiguration**
> OpenIdConfiguration getOpenidConfiguration(orgId)

OpenID Provider configuration (OIDC Discovery 1.0)

Public, CORS-enabled and cacheable (Cache-Control: public, max-age&#x3D;3600). Endpoint URLs are rewritten to the organization&#39;s custom domain when one is active. The same document is served at the RFC 8414 location /.well-known/openid-configuration/orgs/{orgId}/api/v1 and, on a verified custom domain (whose issuer is the bare domain), at /.well-known/openid-configuration.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.WellKnownApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    WellKnownApi apiInstance = new WellKnownApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      OpenIdConfiguration result = apiInstance.getOpenidConfiguration(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WellKnownApi#getOpenidConfiguration");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**OpenIdConfiguration**](OpenIdConfiguration.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | OpenID Provider metadata. Conditional members: client_id_metadata_document_supported (CIMD on, the default), authorization_grant_profiles_supported and the jwt-bearer grant (Cross App Access resource role, Workload Authorization Grant), op_policy_uri / op_tos_uri (the Privacy policy URL and Terms of service URL of the login page settings, when set). |  -  |
| **404** | invalid_tenant — unknown or inactive organization. |  -  |

<a id="getSsfConfiguration"></a>
# **getSsfConfiguration**
> GetSsfConfigurationResponse getSsfConfiguration(orgId)

SSF transmitter configuration metadata

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.WellKnownApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    WellKnownApi apiInstance = new WellKnownApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      GetSsfConfigurationResponse result = apiInstance.getSsfConfiguration(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WellKnownApi#getSsfConfiguration");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**GetSsfConfigurationResponse**](GetSsfConfigurationResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | Transmitter configuration |  -  |
| **404** | Organization not found |  -  |

<a id="oauthCliClientMetadata"></a>
# **oauthCliClientMetadata**
> OauthCliClientMetadataResponse oauthCliClientMetadata(orgId)

Client ID Metadata Document of the LumoAuth CLI

Public and cacheable. The document that the LumoAuth command line tool names as its &#x60;client_id&#x60; when it signs a developer in with the authorization code flow on a loopback address (&#x60;lumo mcp doctor --interactive&#x60;). It identifies a public client with PKCE and grants nothing: the organization treats it like every other metadata-document client (its switch, domain list, loopback policy, scope rules, consent and per-client block apply). The authorization server metadata names this address as &#x60;lumoauth_cli_client_id&#x60;.

### Example
```java
// Import classes:
import io.lumoauth.client.ApiClient;
import io.lumoauth.client.ApiException;
import io.lumoauth.client.Configuration;
import io.lumoauth.client.models.*;
import io.lumoauth.client.api.WellKnownApi;

public class Example {
  public static void main(String[] args) {
    ApiClient defaultClient = Configuration.getDefaultApiClient();
    defaultClient.setBasePath("https://app.lumoauth.dev");

    WellKnownApi apiInstance = new WellKnownApi(defaultClient);
    String orgId = "orgId_example"; // String | 
    try {
      OauthCliClientMetadataResponse result = apiInstance.oauthCliClientMetadata(orgId);
      System.out.println(result);
    } catch (ApiException e) {
      System.err.println("Exception when calling WellKnownApi#oauthCliClientMetadata");
      System.err.println("Status code: " + e.getCode());
      System.err.println("Reason: " + e.getResponseBody());
      System.err.println("Response headers: " + e.getResponseHeaders());
      e.printStackTrace();
    }
  }
}
```

### Parameters

| Name | Type | Description  | Notes |
|------------- | ------------- | ------------- | -------------|
| **orgId** | **String**|  | |

### Return type

[**OauthCliClientMetadataResponse**](OauthCliClientMetadataResponse.md)

### Authorization

No authorization required

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details
| Status code | Description | Response headers |
|-------------|-------------|------------------|
| **200** | The metadata document. |  -  |
| **404** | Organization not found, or the address is not one that this organization goes by. |  -  |

