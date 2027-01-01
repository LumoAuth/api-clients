# lumoauth_api_client.AdminExternalUserIssuersApi

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**check_external_user_token**](AdminExternalUserIssuersApi.md#check_external_user_token) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers/check | Check a token of an identity provider
[**create_external_user_issuer**](AdminExternalUserIssuersApi.md#create_external_user_issuer) | **POST** /orgs/{orgId}/api/v1/admin/external-user-issuers | Register an identity provider for users
[**delete_external_user_issuer**](AdminExternalUserIssuersApi.md#delete_external_user_issuer) | **DELETE** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Remove a registered identity provider for users
[**get_external_user_issuer**](AdminExternalUserIssuersApi.md#get_external_user_issuer) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Get a registered identity provider for users
[**list_external_user_issuers**](AdminExternalUserIssuersApi.md#list_external_user_issuers) | **GET** /orgs/{orgId}/api/v1/admin/external-user-issuers | List the registered identity providers for users
[**update_external_user_issuer**](AdminExternalUserIssuersApi.md#update_external_user_issuer) | **PATCH** /orgs/{orgId}/api/v1/admin/external-user-issuers/{id} | Change a registered identity provider for users


# **check_external_user_token**
> AdminAgentsGetResponse check_external_user_token(org_id, check_external_user_token_request)

Check a token of an identity provider

Runs the checks that the token endpoint makes on a token of a registered identity provider and reports each one. Nothing is stored or changed, no account is created, and the token is not logged. Use a token of a test user. At most 20 checks per minute for one caller.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.admin_agents_get_response import AdminAgentsGetResponse
from lumoauth_api_client.models.check_external_user_token_request import CheckExternalUserTokenRequest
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
    api_instance = lumoauth_api_client.AdminExternalUserIssuersApi(api_client)
    org_id = 'org_id_example' # str | 
    check_external_user_token_request = lumoauth_api_client.CheckExternalUserTokenRequest() # CheckExternalUserTokenRequest | 

    try:
        # Check a token of an identity provider
        api_response = api_instance.check_external_user_token(org_id, check_external_user_token_request)
        print("The response of AdminExternalUserIssuersApi->check_external_user_token:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminExternalUserIssuersApi->check_external_user_token: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **check_external_user_token_request** | [**CheckExternalUserTokenRequest**](CheckExternalUserTokenRequest.md)|  | 

### Return type

[**AdminAgentsGetResponse**](AdminAgentsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The result: accepted, registrationId, registrationName, enabled, checks (each with check, label and state: passed, failed, not_reached or not_asked), failedCheck, fix, and for an accepted token subject, knownUser and expiresInSeconds. |  -  |
**400** | invalid_request: token is missing, not a string or too long |  -  |
**404** | No registration has this id, or none has the issuer of the token |  -  |
**429** | Too many checks; Retry-After says when to try again |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **create_external_user_issuer**
> CreateExternalUserIssuerResponse create_external_user_issuer(org_id, create_external_user_issuer_request)

Register an identity provider for users

Registers an outside issuer whose tokens prove which user an agent acts for. From then on an agent on the list can exchange a token of that issuer at the token endpoint. The plan sets how many registrations an organization may have. A call with a user token needs a sign-in in the last 10 minutes.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.create_external_user_issuer_request import CreateExternalUserIssuerRequest
from lumoauth_api_client.models.create_external_user_issuer_response import CreateExternalUserIssuerResponse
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
    api_instance = lumoauth_api_client.AdminExternalUserIssuersApi(api_client)
    org_id = 'org_id_example' # str | 
    create_external_user_issuer_request = lumoauth_api_client.CreateExternalUserIssuerRequest() # CreateExternalUserIssuerRequest | 

    try:
        # Register an identity provider for users
        api_response = api_instance.create_external_user_issuer(org_id, create_external_user_issuer_request)
        print("The response of AdminExternalUserIssuersApi->create_external_user_issuer:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminExternalUserIssuersApi->create_external_user_issuer: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **create_external_user_issuer_request** | [**CreateExternalUserIssuerRequest**](CreateExternalUserIssuerRequest.md)|  | 

### Return type

[**CreateExternalUserIssuerResponse**](CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**201** | The registration |  -  |
**400** | invalid_request: a field is missing, unknown or malformed; details.field names it |  -  |
**403** | forbidden: the list names a scope or an agent that you may not give; feature_not_in_plan or plan_limit_reached: the plan does not allow the registration |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **delete_external_user_issuer**
> DeleteExternalUserIssuerResponse delete_external_user_issuer(org_id, id)

Remove a registered identity provider for users

The token endpoint refuses the tokens of this issuer from now on, and the tokens that agents hold for its users are ended. The accounts stay in the users list: no agent can get a token for them, and they cannot sign in. A later registration of the same issuer creates new accounts. A call with a user token needs a sign-in in the last 10 minutes.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.delete_external_user_issuer_response import DeleteExternalUserIssuerResponse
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
    api_instance = lumoauth_api_client.AdminExternalUserIssuersApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 

    try:
        # Remove a registered identity provider for users
        api_response = api_instance.delete_external_user_issuer(org_id, id)
        print("The response of AdminExternalUserIssuersApi->delete_external_user_issuer:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminExternalUserIssuersApi->delete_external_user_issuer: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 

### Return type

[**DeleteExternalUserIssuerResponse**](DeleteExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | Removed |  -  |
**404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **get_external_user_issuer**
> CreateExternalUserIssuerResponse get_external_user_issuer(org_id, id)

Get a registered identity provider for users

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.create_external_user_issuer_response import CreateExternalUserIssuerResponse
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
    api_instance = lumoauth_api_client.AdminExternalUserIssuersApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 

    try:
        # Get a registered identity provider for users
        api_response = api_instance.get_external_user_issuer(org_id, id)
        print("The response of AdminExternalUserIssuersApi->get_external_user_issuer:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminExternalUserIssuersApi->get_external_user_issuer: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 

### Return type

[**CreateExternalUserIssuerResponse**](CreateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The registration |  -  |
**404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **list_external_user_issuers**
> ListExternalUserIssuersResponse list_external_user_issuers(org_id)

List the registered identity providers for users

Every registration of the organization, newest first, each with the number of accounts that it has created.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.list_external_user_issuers_response import ListExternalUserIssuersResponse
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
    api_instance = lumoauth_api_client.AdminExternalUserIssuersApi(api_client)
    org_id = 'org_id_example' # str | 

    try:
        # List the registered identity providers for users
        api_response = api_instance.list_external_user_issuers(org_id)
        print("The response of AdminExternalUserIssuersApi->list_external_user_issuers:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminExternalUserIssuersApi->list_external_user_issuers: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 

### Return type

[**ListExternalUserIssuersResponse**](ListExternalUserIssuersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The registrations |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **update_external_user_issuer**
> UpdateExternalUserIssuerResponse update_external_user_issuer(org_id, id, update_external_user_issuer_request)

Change a registered identity provider for users

Changes the fields that you send; the others keep their value. The issuer cannot be changed. A change of the keys, audiences, authorized parties, required claims or scopes, and switching the registration off, end the tokens that agents hold for its users. Removing an agent ends the tokens of that agent. Switching a registration on needs the plan feature; every other change does not. A call with a user token needs a sign-in in the last 10 minutes.

### Example

* Api Key Authentication (ApiKeyAuth):
* Bearer (JWT) Authentication (BearerAuth):

```python
import lumoauth_api_client
from lumoauth_api_client.models.update_external_user_issuer_request import UpdateExternalUserIssuerRequest
from lumoauth_api_client.models.update_external_user_issuer_response import UpdateExternalUserIssuerResponse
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
    api_instance = lumoauth_api_client.AdminExternalUserIssuersApi(api_client)
    org_id = 'org_id_example' # str | 
    id = 'id_example' # str | 
    update_external_user_issuer_request = lumoauth_api_client.UpdateExternalUserIssuerRequest() # UpdateExternalUserIssuerRequest | 

    try:
        # Change a registered identity provider for users
        api_response = api_instance.update_external_user_issuer(org_id, id, update_external_user_issuer_request)
        print("The response of AdminExternalUserIssuersApi->update_external_user_issuer:\n")
        pprint(api_response)
    except Exception as e:
        print("Exception when calling AdminExternalUserIssuersApi->update_external_user_issuer: %s\n" % e)
```



### Parameters


Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **org_id** | **str**|  | 
 **id** | **str**|  | 
 **update_external_user_issuer_request** | [**UpdateExternalUserIssuerRequest**](UpdateExternalUserIssuerRequest.md)|  | 

### Return type

[**UpdateExternalUserIssuerResponse**](UpdateExternalUserIssuerResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

### HTTP response details

| Status code | Description | Response headers |
|-------------|-------------|------------------|
**200** | The registration, the parts that changed and the number of tokens that were ended |  -  |
**400** | invalid_request: a field is unknown or malformed; details.field names it |  -  |
**403** | forbidden: the change names a scope or an agent that you may not give; feature_not_in_plan: switching on needs the plan feature; plan_limit_reached: switching on needs a free place of the plan&#39;s number of registrations |  -  |
**404** | Registration not found |  -  |

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

