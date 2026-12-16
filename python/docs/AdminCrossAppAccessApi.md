# lumoauth_api_client.AdminCrossAppAccessApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**admin_cross_app_access_client_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_client_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client
[**admin_cross_app_access_client_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_client_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
[**admin_cross_app_access_issuers_create**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_create) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access
[**admin_cross_app_access_issuers_delete**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access
[**admin_cross_app_access_issuers_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access
[**admin_cross_app_access_issuers_list**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_list) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access
[**admin_cross_app_access_issuers_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_issuers_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change)
[**admin_cross_app_access_policies_create**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_create) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy
[**admin_cross_app_access_policies_delete**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_delete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy
[**admin_cross_app_access_policies_get**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_get) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy
[**admin_cross_app_access_policies_list**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_list) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies
[**admin_cross_app_access_policies_update**](AdminCrossAppAccessApi.md#admin_cross_app_access_policies_update) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change)


# **admin_cross_app_access_client_get**
> AdminCrossAppAccessClientGetResponse admin_cross_app_access_client_get(org_id, client_id)

Get the Cross App Access flags of an OAuth client

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_client_get_response import AdminCrossAppAccessClientGetResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    client_id = 'client_id_example' # str | 

    try:
        # Get the Cross App Access flags of an OAuth client
        api_response = api_instance.admin_cross_app_access_client_get(org_id, client_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_client_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_client_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **client_id** | **str**|  | 

### Return type

[**AdminCrossAppAccessClientGetResponse**](AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The flags |  -  |
**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_client_update**
> AdminCrossAppAccessClientUpdateResponse admin_cross_app_access_client_update(org_id, client_id, cross_app_access_client_write)

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_client_update_response import AdminCrossAppAccessClientUpdateResponse
from lumoauth_api_client.models.cross_app_access_client_write import CrossAppAccessClientWrite
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    client_id = 'client_id_example' # str | 
    cross_app_access_client_write = lumoauth_api_client.CrossAppAccessClientWrite() # CrossAppAccessClientWrite | 

    try:
        # Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
        api_response = api_instance.admin_cross_app_access_client_update(org_id, client_id, cross_app_access_client_write)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_client_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_client_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **client_id** | **str**|  | 
 **cross_app_access_client_write** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md)|  | 

### Return type

[**AdminCrossAppAccessClientUpdateResponse**](AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated |  -  |
**400** | A field is invalid, or a public client should redeem assertions. |  -  |
**403** | The client holds a privilege that the caller may not hand out. |  -  |
**404** | OAuth client not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_issuers_create**
> AdminCrossAppAccessIssuersCreateResponse admin_cross_app_access_issuers_create(org_id, cross_app_access_issuer_write)

Register a trusted issuer of Cross App Access

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_issuers_create_response import AdminCrossAppAccessIssuersCreateResponse
from lumoauth_api_client.models.cross_app_access_issuer_write import CrossAppAccessIssuerWrite
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    cross_app_access_issuer_write = lumoauth_api_client.CrossAppAccessIssuerWrite() # CrossAppAccessIssuerWrite | 

    try:
        # Register a trusted issuer of Cross App Access
        api_response = api_instance.admin_cross_app_access_issuers_create(org_id, cross_app_access_issuer_write)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_issuers_create:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_create: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **cross_app_access_issuer_write** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md)|  | 

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | Registered |  -  |
**400** | A field is missing, unknown or invalid (details names each one), or the issuer is already registered. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_issuers_delete**
> MessageResponse admin_cross_app_access_issuers_delete(org_id, issuer_id)

Remove a trusted issuer of Cross App Access

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.message_response import MessageResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    issuer_id = 'issuer_id_example' # str | 

    try:
        # Remove a trusted issuer of Cross App Access
        api_response = api_instance.admin_cross_app_access_issuers_delete(org_id, issuer_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_issuers_delete:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_delete: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **issuer_id** | **str**|  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Removed |  -  |
**404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_issuers_get**
> AdminCrossAppAccessIssuersGetResponse admin_cross_app_access_issuers_get(org_id, issuer_id)

Get a trusted issuer of Cross App Access

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_issuers_get_response import AdminCrossAppAccessIssuersGetResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    issuer_id = 'issuer_id_example' # str | 

    try:
        # Get a trusted issuer of Cross App Access
        api_response = api_instance.admin_cross_app_access_issuers_get(org_id, issuer_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_issuers_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **issuer_id** | **str**|  | 

### Return type

[**AdminCrossAppAccessIssuersGetResponse**](AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The trusted issuer |  -  |
**404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_issuers_list**
> AdminCrossAppAccessIssuersListResponse admin_cross_app_access_issuers_list(org_id)

List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_issuers_list_response import AdminCrossAppAccessIssuersListResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # List the trusted issuers of Cross App Access
        api_response = api_instance.admin_cross_app_access_issuers_list(org_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_issuers_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**AdminCrossAppAccessIssuersListResponse**](AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Trusted issuers |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_issuers_update**
> AdminCrossAppAccessIssuersCreateResponse admin_cross_app_access_issuers_update(org_id, issuer_id, cross_app_access_issuer_write)

Update a trusted issuer of Cross App Access (only the fields that are sent change)

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_issuers_create_response import AdminCrossAppAccessIssuersCreateResponse
from lumoauth_api_client.models.cross_app_access_issuer_write import CrossAppAccessIssuerWrite
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    issuer_id = 'issuer_id_example' # str | 
    cross_app_access_issuer_write = lumoauth_api_client.CrossAppAccessIssuerWrite() # CrossAppAccessIssuerWrite | 

    try:
        # Update a trusted issuer of Cross App Access (only the fields that are sent change)
        api_response = api_instance.admin_cross_app_access_issuers_update(org_id, issuer_id, cross_app_access_issuer_write)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_issuers_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_issuers_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **issuer_id** | **str**|  | 
 **cross_app_access_issuer_write** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md)|  | 

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated |  -  |
**400** | A field is unknown or invalid (details names each one). |  -  |
**404** | Trusted issuer not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_policies_create**
> AdminCrossAppAccessPoliciesCreateResponse admin_cross_app_access_policies_create(org_id, cross_app_access_policy_write)

Create a Cross App Access grant policy

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_policies_create_response import AdminCrossAppAccessPoliciesCreateResponse
from lumoauth_api_client.models.cross_app_access_policy_write import CrossAppAccessPolicyWrite
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    cross_app_access_policy_write = lumoauth_api_client.CrossAppAccessPolicyWrite() # CrossAppAccessPolicyWrite | 

    try:
        # Create a Cross App Access grant policy
        api_response = api_instance.admin_cross_app_access_policies_create(org_id, cross_app_access_policy_write)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_policies_create:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_create: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **cross_app_access_policy_write** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md)|  | 

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | Created |  -  |
**400** | A field is missing, unknown or invalid (details names each one), or the application already has a policy for this target. |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_policies_delete**
> MessageResponse admin_cross_app_access_policies_delete(org_id, policy_id)

Delete a Cross App Access grant policy

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.message_response import MessageResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    policy_id = 'policy_id_example' # str | 

    try:
        # Delete a Cross App Access grant policy
        api_response = api_instance.admin_cross_app_access_policies_delete(org_id, policy_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_policies_delete:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_delete: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **policy_id** | **str**|  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Deleted |  -  |
**404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_policies_get**
> AdminCrossAppAccessPoliciesGetResponse admin_cross_app_access_policies_get(org_id, policy_id)

Get a Cross App Access grant policy

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_policies_get_response import AdminCrossAppAccessPoliciesGetResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    policy_id = 'policy_id_example' # str | 

    try:
        # Get a Cross App Access grant policy
        api_response = api_instance.admin_cross_app_access_policies_get(org_id, policy_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_policies_get:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_get: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **policy_id** | **str**|  | 

### Return type

[**AdminCrossAppAccessPoliciesGetResponse**](AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The policy |  -  |
**404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_policies_list**
> AdminCrossAppAccessPoliciesListResponse admin_cross_app_access_policies_list(org_id)

List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_policies_list_response import AdminCrossAppAccessPoliciesListResponse
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # List the Cross App Access grant policies
        api_response = api_instance.admin_cross_app_access_policies_list(org_id)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_policies_list:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_list: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**AdminCrossAppAccessPoliciesListResponse**](AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Grant policies |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **admin_cross_app_access_policies_update**
> AdminCrossAppAccessPoliciesCreateResponse admin_cross_app_access_policies_update(org_id, policy_id, cross_app_access_policy_write)

Update a Cross App Access grant policy (only the fields that are sent change)

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_cross_app_access_policies_create_response import AdminCrossAppAccessPoliciesCreateResponse
from lumoauth_api_client.models.cross_app_access_policy_write import CrossAppAccessPolicyWrite
from lumoauth_api_client.rest import ApiException
from pprint import pprint

# Defining the host is optional and defaults to https://app.lumoauth.dev
# See configuration.py for a list of all supported configuration parameters.
configuration = lumoauth_api_client.Configuration(
    host = "https://app.lumoauth.dev"
)

# The client must configure the authentication and authorization parameters
# in accordance with the API server security policy.
# Examples for each auth method are provided below, use the example that
# satisfies your auth use case.

# Configure API key authorization: ApiKeyAuth
configuration.api_key['ApiKeyAuth'] = os.environ["API_KEY"]

# Uncomment below to setup prefix (e.g. Bearer) for API key, if needed
# configuration.api_key_prefix['ApiKeyAuth'] = 'Bearer'

# Configure Bearer authorization (JWT): BearerAuth
configuration = lumoauth_api_client.Configuration(
    access_token = os.environ["BEARER_TOKEN"]
)

# Enter a context with an instance of the API client
with lumoauth_api_client.ApiClient(configuration) as api_client:
    # Create an instance of the API class
    api_instance = lumoauth_api_client.AdminCrossAppAccessApi(api_client)
    org_id = 'org_id_example' # str | 
    policy_id = 'policy_id_example' # str | 
    cross_app_access_policy_write = lumoauth_api_client.CrossAppAccessPolicyWrite() # CrossAppAccessPolicyWrite | 

    try:
        # Update a Cross App Access grant policy (only the fields that are sent change)
        api_response = api_instance.admin_cross_app_access_policies_update(org_id, policy_id, cross_app_access_policy_write)
        print("The response of AdminCrossAppAccessApi->admin_cross_app_access_policies_update:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminCrossAppAccessApi->admin_cross_app_access_policies_update: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **policy_id** | **str**|  | 
 **cross_app_access_policy_write** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md)|  | 

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Updated |  -  |
**400** | A field is unknown or invalid (details names each one). |  -  |
**404** | Grant policy not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

