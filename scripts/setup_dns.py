import os
import requests
import json

# --- Configuration ---
DOMAIN_NAME = "mycfg.sh"
API_TOKEN_FILE = ".env.token"
# -------------------

def get_api_token():
    try:
        with open(API_TOKEN_FILE, 'r') as f:
            token_line = f.readline().strip()
            if token_line.startswith("CLOUDFLARE_API_TOKEN="):
                return token_line.split('=', 1)[1]
            else:
                raise ValueError(f"'{API_TOKEN_FILE}' must contain CLOUDFLARE_API_TOKEN=<YOUR_TOKEN>")
    except FileNotFoundError:
        print(f"Error: '{API_TOKEN_FILE}' not found. Please create it with CLOUDFLARE_API_TOKEN=<YOUR_TOKEN>")
        exit(1)
    except Exception as e:
        print(f"Error reading API token from '{API_TOKEN_FILE}': {e}")
        exit(1)

def cloudflare_api_call(method, endpoint, token, data=None):
    headers = {
        "Authorization": f"Bearer {token}",
        "Content-Type": "application/json"
    }
    url = f"https://api.cloudflare.com/client/v4/{endpoint}"
    
    try:
        if method == "GET":
            response = requests.get(url, headers=headers)
        elif method == "POST":
            response = requests.post(url, headers=headers, data=json.dumps(data))
        elif method == "DELETE":
            response = requests.delete(url, headers=headers)
        else:
            raise ValueError(f"Unsupported HTTP method: {method}")
        
        response.raise_for_status() # Raise an exception for HTTP errors
        return response.json()
    except requests.exceptions.RequestException as e:
        print(f"Cloudflare API error: {e}")
        if response and response.content:
            print(f"Response content: {response.content.decode()}")
        exit(1)

def get_zone_id(token, domain):
    print(f"Fetching Zone ID for {domain}...")
    response = cloudflare_api_call("GET", f"zones?name={domain}", token)
    if response and response.get('success') and response.get('result'):
        return response['result'][0]['id']
    else:
        print(f"Error: Could not find Zone ID for {domain}.")
        exit(1)

def cleanup_dns_records(token, zone_id):
    print(f"Fetching DNS records for Zone ID: {zone_id}...")
    response = cloudflare_api_call("GET", f"zones/{zone_id}/dns_records", token)
    
    records_to_delete = []
    if response and response.get('success') and response.get('result'):
        for record in response['result']:
            # Target A and CNAME records that might be from a parking page or old setup
            # We specifically target 'mycfg.sh' and 'www.mycfg.sh'
            if record['type'] in ["A", "CNAME"] and (record['name'] == DOMAIN_NAME or record['name'] == f"www.{DOMAIN_NAME}"):
                records_to_delete.append(record)
    
    if not records_to_delete:
        print("No A or CNAME records for 'mycfg.sh' or 'www.mycfg.sh' found to delete. DNS clean!")
        return

    print("Found records to delete:")
    for record in records_to_delete:
        print(f"  - Type: {record['type']}, Name: {record['name']}, Content: {record['content']}")
        print(f"  Deleting record {record['id']}...")
        cloudflare_api_call("DELETE", f"zones/{zone_id}/dns_records/{record['id']}", token)
        print("  Deleted.")
    print("DNS cleanup complete.")

if __name__ == "__main__":
    print("Starting Cloudflare DNS cleanup script...")
    
    # 1. Create scripts directory if it doesn't exist
    os.makedirs('scripts', exist_ok=True)

    # 2. Get API Token
    api_token = get_api_token()
    
    # 3. Get Zone ID
    zone_id = get_zone_id(api_token, DOMAIN_NAME)
    
    # 4. Cleanup DNS Records
    cleanup_dns_records(api_token, zone_id)
    
    print("DNS script finished.")
